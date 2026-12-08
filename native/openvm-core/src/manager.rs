use crate::{image, qmp, seed, types::*};
use anyhow::{Context, Result, bail, ensure};
use serde_json::json;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Stdio,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::AsyncReadExt,
    process::{Child, Command},
    sync::{Mutex as AsyncMutex, Semaphore},
};

struct Session {
    info: SessionInfo,
    dir: PathBuf,
    child: Child,
    idle_mib: u64,
    last_call: u64,
}
pub struct Manager {
    sessions: AsyncMutex<BTreeMap<String, Session>>,
    lifecycle: AsyncMutex<()>,
    stopping: AtomicBool,
    pub image: Arc<Mutex<ImageStatus>>,
    prepare_lock: AsyncMutex<()>,
    commands: Semaphore,
}
impl Manager {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            stopping: AtomicBool::new(false),
            sessions: AsyncMutex::new(BTreeMap::new()),
            lifecycle: AsyncMutex::new(()),
            image: Arc::new(Mutex::new(ImageStatus::default())),
            prepare_lock: AsyncMutex::new(()),
            commands: Semaphore::new(4),
        })
    }
    pub async fn prepare(&self) -> Result<PathBuf> {
        let _guard = self.prepare_lock.lock().await;
        let result = image::prepare(self.image.clone()).await;
        if let Err(e) = &result {
            self.image.lock().unwrap().message = format!("{e:#}");
        }
        result
    }
    pub async fn status(&self) -> Status {
        let image = self.image.lock().unwrap().clone();
        let sessions = self
            .sessions
            .lock()
            .await
            .values()
            .map(|s| s.info.clone())
            .collect();
        Status {
            version: env!("CARGO_PKG_VERSION").into(),
            architecture: image::architecture().into(),
            image,
            sessions,
            skill_installed: crate::skill::installed(),
        }
    }
    pub async fn create(self: &Arc<Self>, config: CreateSession) -> Result<SessionInfo> {
        config.validate()?;
        ensure!(
            !self.stopping.load(Ordering::SeqCst),
            "Service is shutting down"
        );
        let _guard = self.lifecycle.lock().await;
        ensure!(
            self.sessions.lock().await.len() < 2,
            "This local host supports at most two simultaneous sessions"
        );
        let base = self.prepare().await?;
        ensure!(
            !self.stopping.load(Ordering::SeqCst),
            "Service is shutting down"
        );
        let id = uuid::Uuid::new_v4().to_string();
        let dir = data_dir().join("sessions").join(&id);
        private_dir(&dir)?;
        let result = self.spawn(&id, &dir, &base, &config).await;
        match result {
            Ok(session) => {
                let info = session.info.clone();
                self.sessions.lock().await.insert(id.clone(), session);
                let manager = self.clone();
                tokio::spawn(async move {
                    manager.wait_ready(id).await;
                });
                Ok(info)
            }
            Err(e) => {
                let _ = std::fs::remove_dir_all(&dir);
                Err(e)
            }
        }
    }
    async fn spawn(&self, id: &str, dir: &Path, base: &Path, c: &CreateSession) -> Result<Session> {
        let key = dir.join("id_ed25519");
        run(Command::new("ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-f"])
            .arg(&key))
        .await?;
        let public = std::fs::read_to_string(key.with_extension("pub"))?;
        let user = format!(
            "#cloud-config\nusers:\n  - name: ubuntu\n    groups: [sudo]\n    sudo: ALL=(ALL) NOPASSWD:ALL\n    shell: /bin/bash\n    lock_passwd: true\n    ssh_authorized_keys:\n      - {}\nssh_pwauth: false\ndisable_root: true\npackage_update: false\n",
            public.trim()
        );
        use base64::Engine;
        let wallpaper = base64::engine::general_purpose::STANDARD
            .encode(include_bytes!("../../../assets/openvm-wallpaper.jpg"));
        let user = format!(
            "{user}write_files:\n  - path: /usr/local/share/backgrounds/openvm.jpg\n    encoding: b64\n    permissions: '0644'\n    content: {wallpaper}\n"
        );
        seed::write(
            &dir.join("seed.iso"),
            &user,
            &format!("instance-id: {id}\nlocal-hostname: openvm\n"),
        )?;
        let disk = dir.join("disk.qcow2");
        run(Command::new("qemu-img")
            .args(["create", "-q", "-f", "qcow2", "-F", "qcow2", "-b"])
            .arg(base)
            .arg(&disk)
            .arg("12G"))
        .await?;
        // The SSH listener is loopback-only. A failed bind causes the owned QEMU to exit.
        let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        drop(listener);
        let arch = image::architecture();
        let accelerated = if cfg!(target_os = "macos") {
            "hvf"
        } else if Path::new("/dev/kvm").exists() {
            "kvm"
        } else {
            "tcg"
        };
        let mut command = Command::new(if arch == "arm64" {
            "qemu-system-aarch64"
        } else {
            "qemu-system-x86_64"
        });
        if arch == "arm64" {
            command.args([
                "-machine",
                "virt,memory-backend=ram",
                "-cpu",
                if accelerated == "tcg" {
                    "cortex-a72"
                } else {
                    "host"
                },
            ]);
            let bios = find_firmware()?;
            command.arg("-bios").arg(bios);
        } else {
            command.args([
                "-machine",
                "q35,memory-backend=ram",
                "-cpu",
                if accelerated == "tcg" { "max" } else { "host" },
            ]);
        }
        let ram = dir.join("ram.bin");
        private_write(&ram, &[])?;
        command
            .arg("-name")
            .arg(format!("openvm-{id}"))
            .arg("-pidfile")
            .arg(dir.join("qemu.pid"));
        command.args(["-accel",accelerated,"-smp","2","-m",&c.memory_mib.to_string(),"-object"])
   .arg(format!("memory-backend-file,id=ram,size={}M,mem-path={},share=on,prealloc=off,discard-data=on",c.memory_mib,qemu_escape(&ram)))
   .arg("-drive").arg(format!("file={},if=virtio,format=qcow2,discard=unmap",qemu_escape(&disk)))
   .arg("-drive").arg(format!("file={},if=virtio,format=raw,readonly=on",qemu_escape(&dir.join("seed.iso"))))
   .args(["-device","virtio-balloon-pci,id=balloon0,free-page-reporting=on","-netdev"])
   .arg(format!("user,id=net0,hostfwd=tcp:127.0.0.1:{port}-:22"))
   .args(["-device","virtio-net-pci,netdev=net0","-display","none","-serial"])
   .arg(format!("file:{}",dir.join("serial.log").display()))
   .arg("-qmp").arg(format!("unix:{},server=on,wait=off",qemu_escape(&dir.join("qmp.sock"))))
   .arg("-no-reboot").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::from(std::fs::File::create(dir.join("qemu.log"))?)).kill_on_drop(true);
        let child = command
            .spawn()
            .context("Cannot start QEMU. Install QEMU and add it to PATH.")?;
        let pid = child.id().context("Missing QEMU pid")?;
        let at = now();
        Ok(Session {
            info: SessionInfo {
                id: id.into(),
                name: c.name.clone(),
                distribution: "Ubuntu 24.04 LTS".into(),
                status: "booting".into(),
                created_at: at,
                expires_at: at + c.ttl_seconds,
                ssh_port: port,
                pid,
                accelerator: accelerated.into(),
                memory: MemoryStats {
                    configured_mib: c.memory_mib,
                    target_mib: c.memory_mib,
                    ..Default::default()
                },
                active_commands: 0,
                desktop_status: None,
            },
            dir: dir.into(),
            child,
            idle_mib: c.idle_memory_mib,
            last_call: at,
        })
    }
    async fn wait_ready(self: Arc<Self>, id: String) {
        for _ in 0..180 {
            let data = {
                let mut sessions = self.sessions.lock().await;
                let Some(s) = sessions.get_mut(&id) else {
                    return;
                };
                if let Ok(Some(_)) = s.child.try_wait() {
                    s.info.status = format!(
                        "error: {}",
                        std::fs::read_to_string(s.dir.join("qemu.log"))
                            .unwrap_or_default()
                            .chars()
                            .take(300)
                            .collect::<String>()
                    );
                    return;
                }
                (s.dir.clone(), s.info.ssh_port)
            };
            let mut ssh = ssh_command(&data.0, data.1);
            ssh.arg("cloud-init status --wait >/dev/null 2>&1; test -e /var/lib/cloud/instance/boot-finished");
            if let Ok(Ok(output)) = tokio::time::timeout(Duration::from_secs(4), ssh.output()).await
                && output.status.success()
            {
                let mut sessions = self.sessions.lock().await;
                if let Some(s) = sessions.get_mut(&id) {
                    s.info.status = "ready".into();
                    s.last_call = now();
                }
                drop(sessions);
                let _=qmp::command(&data.0.join("qmp.sock"),"qom-set",json!({"path":"/machine/peripheral/balloon0","property":"guest-stats-polling-interval","value":5})).await;
                return;
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        if let Some(s) = self.sessions.lock().await.get_mut(&id) {
            s.info.status="error: Ubuntu SSH readiness timed out; inspect session logs or destroy the session".into();
        }
    }
    pub async fn execute(&self, id: &str, request: ExecRequest) -> Result<ExecResult> {
        ensure!(request.command.len() <= 65536, "Command exceeds 64 KiB");
        ensure!(
            (1..=900).contains(&request.timeout_seconds),
            "Command timeout must be 1–900 seconds"
        );
        let _permit = self.commands.acquire().await?;
        let (dir, port, target) = {
            let mut sessions = self.sessions.lock().await;
            let s = sessions.get_mut(id).context("Unknown session")?;
            ensure!(
                s.info.status == "ready",
                "Ubuntu is not ready: {}",
                s.info.status
            );
            s.info.active_commands += 1;
            s.last_call = now();
            (s.dir.clone(), s.info.ssh_port, s.info.memory.configured_mib)
        };
        let start = std::time::Instant::now();
        let result = async {
            self.set_budget(id, target).await?;
            let remote = format!(
                "timeout -s KILL {}s bash -lc {}",
                request.timeout_seconds,
                shell_quote(&request.command)
            );
            let mut command = ssh_command(&dir, port);
            command
                .arg(remote)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            let mut child = command.spawn()?;
            let out = child.stdout.take().unwrap();
            let err = child.stderr.take().unwrap();
            let stdout = tokio::spawn(bounded_read(out));
            let stderr = tokio::spawn(bounded_read(err));
            let status = tokio::time::timeout(
                Duration::from_secs(request.timeout_seconds + 10),
                child.wait(),
            )
            .await
            .context("SSH command timed out; guest timeout bounds the workload")??;
            let (out, ot) = stdout.await??;
            let (err, et) = stderr.await??;
            Ok(ExecResult {
                stdout: out,
                stderr: err,
                exit_code: status.code().unwrap_or(-1),
                elapsed_ms: start.elapsed().as_millis() as u64,
                truncated: ot || et,
            })
        }
        .await;
        if let Some(s) = self.sessions.lock().await.get_mut(id) {
            s.info.active_commands = s.info.active_commands.saturating_sub(1);
            s.last_call = now();
        }
        result
    }
    pub async fn open_desktop(&self, id: &str) -> Result<serde_json::Value> {
        {
            let mut sessions = self.sessions.lock().await;
            let s = sessions.get_mut(id).context("Unknown session")?;
            ensure!(s.info.status == "ready", "Ubuntu must finish booting first");
            ensure!(
                s.info.desktop_status.as_deref() != Some("preparing"),
                "Desktop setup is already running"
            );
            s.info.desktop_status = Some("preparing".into());
        }
        let command = r#"set -eu
if ! command -v Xvfb >/dev/null || ! command -v xfce4-session >/dev/null || ! command -v scrot >/dev/null; then
 sudo env DEBIAN_FRONTEND=noninteractive apt-get update -qq
 sudo env DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends xvfb xfce4-session xfwm4 xfce4-panel xfdesktop4 xfce4-settings thunar xfce4-terminal mousepad dbus-x11 scrot xdotool fonts-dejavu-core x11-xserver-utils
fi
if ! DISPLAY=:99 xdotool getdisplaygeometry >/dev/null 2>&1; then
 nohup Xvfb :99 -screen 0 1280x800x24 -ac -nolisten tcp -noreset >/tmp/openvm-xvfb.log 2>&1 </dev/null &
 for i in $(seq 1 40); do DISPLAY=:99 xdotool getdisplaygeometry >/dev/null 2>&1 && break; sleep 0.25; done
fi
if ! pgrep -u ubuntu -x xfce4-session >/dev/null; then
 DISPLAY=:99 nohup dbus-run-session -- xfce4-session >/tmp/openvm-xfce.log 2>&1 </dev/null &
fi
sleep 2
export DISPLAY=:99
pid=$(pgrep -u ubuntu -x xfce4-session | head -1)
export DBUS_SESSION_BUS_ADDRESS=$(tr '\0' '\n' < /proc/$pid/environ | sed -n 's/^DBUS_SESSION_BUS_ADDRESS=//p')
if [ -f /usr/local/share/backgrounds/openvm.jpg ]; then
 xfconf-query -c xfce4-desktop -l | grep '/last-image$' | while read -r property; do xfconf-query -c xfce4-desktop -p "$property" -s /usr/local/share/backgrounds/openvm.jpg; done
fi
DISPLAY=:99 xdotool getdisplaygeometry
"#;
        let result = self
            .execute(
                id,
                ExecRequest {
                    command: command.into(),
                    timeout_seconds: 900,
                },
            )
            .await;
        let good = result.as_ref().is_ok_and(|r| r.exit_code == 0);
        {
            let mut sessions = self.sessions.lock().await;
            if let Some(s) = sessions.get_mut(id) {
                s.info.desktop_status = Some(if good { "ready" } else { "error" }.into());
            }
        }
        let result = result?;
        ensure!(
            result.exit_code == 0,
            "Desktop setup failed: {} {}",
            result.stderr,
            result.stdout
        );
        Ok(json!({"ready":true,"width":1280,"height":800,"desktop":"Xfce on Ubuntu 24.04 LTS"}))
    }
    pub async fn screenshot(&self, id: &str) -> Result<serde_json::Value> {
        use base64::Engine;
        let result=self.execute(id,ExecRequest{command:r#"frame=$(mktemp --suffix=.jpg /tmp/openvm-frame-XXXXXX); trap 'rm -f -- "$frame"' EXIT; DISPLAY=:99 scrot -o -z -q 85 "$frame" && base64 -w0 "$frame""#.into(),timeout_seconds:15}).await?;
        ensure!(
            result.exit_code == 0 && !result.truncated,
            "Cannot capture the Ubuntu desktop: {}",
            result.stderr
        );
        let image = result.stdout.trim();
        base64::engine::general_purpose::STANDARD
            .decode(image)
            .context("Invalid guest screenshot")?;
        Ok(json!({"image_base64":image,"mime_type":"image/jpeg","width":1280,"height":800}))
    }
    pub async fn desktop_input(
        &self,
        id: &str,
        input: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let kind = input["kind"].as_str().context("Input kind required")?;
        let command = match kind {
            "click" | "down" | "up" | "move" => {
                let x = input["x"].as_u64().context("x required")?;
                let y = input["y"].as_u64().context("y required")?;
                ensure!(x < 1280 && y < 800, "Coordinates out of range");
                let button = input["button"].as_u64().unwrap_or(1);
                ensure!((1..=5).contains(&button), "Invalid mouse button");
                format!(
                    "DISPLAY=:99 xdotool mousemove {x} {y}{}",
                    match kind {
                        "click" => format!(" click {button}"),
                        "down" => format!(" mousedown {button}"),
                        "up" => format!(" mouseup {button}"),
                        _ => String::new(),
                    }
                )
            }
            "drag" => {
                let x = input["x"].as_u64().context("x required")?;
                let y = input["y"].as_u64().context("y required")?;
                let tx = input["to_x"].as_u64().context("to_x required")?;
                let ty = input["to_y"].as_u64().context("to_y required")?;
                ensure!(
                    x < 1280 && tx < 1280 && y < 800 && ty < 800,
                    "Drag coordinates out of range"
                );
                format!(
                    "DISPLAY=:99 xdotool mousemove {x} {y} mousedown 1 sleep 0.15 mousemove {tx} {ty} sleep 0.15 mouseup 1"
                )
            }
            "text" => {
                let text = input["text"].as_str().context("text required")?;
                ensure!(text.len() <= 8192, "Text exceeds 8 KiB");
                format!(
                    "DISPLAY=:99 xdotool type --clearmodifiers -- {}",
                    shell_quote(text)
                )
            }
            "key" => {
                let key = input["key"].as_str().context("key required")?;
                ensure!(
                    key.len() <= 80
                        && key
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'_'),
                    "Invalid key name"
                );
                format!(
                    "DISPLAY=:99 xdotool key --clearmodifiers -- {}",
                    shell_quote(key)
                )
            }
            _ => bail!("Unknown input kind"),
        };
        let result = self
            .execute(
                id,
                ExecRequest {
                    command,
                    timeout_seconds: 15,
                },
            )
            .await?;
        ensure!(
            result.exit_code == 0,
            "Desktop input failed: {}",
            result.stderr
        );
        // A fresh frame is returned only after an explicit input request.
        tokio::time::sleep(Duration::from_millis(120)).await;
        if input["capture"] == true {
            self.screenshot(id).await
        } else {
            Ok(json!({"applied":true}))
        }
    }
    pub async fn set_budget(&self, id: &str, mib: u64) -> Result<()> {
        let path = {
            let sessions = self.sessions.lock().await;
            let s = sessions.get(id).context("Unknown session")?;
            ensure!(
                (512..=s.info.memory.configured_mib).contains(&mib),
                "Budget must be between 512 MiB and configured RAM"
            );
            s.dir.join("qmp.sock")
        };
        qmp::command(&path, "balloon", json!({"value":mib*1024*1024})).await?;
        if let Some(s) = self.sessions.lock().await.get_mut(id) {
            s.info.memory.target_mib = mib;
        }
        Ok(())
    }
    pub async fn set_paused(&self, id: &str, paused: bool) -> Result<()> {
        // Keep this lock through QMP so new guest operations cannot race a pause.
        let mut sessions = self.sessions.lock().await;
        let session = sessions.get_mut(id).context("Unknown session")?;
        ensure!(
            matches!(session.info.status.as_str(), "ready" | "paused"),
            "Computer must finish booting first"
        );
        ensure!(
            session.info.active_commands == 0,
            "Wait for active guest operations to finish"
        );
        qmp::command(
            &session.dir.join("qmp.sock"),
            if paused { "stop" } else { "cont" },
            json!({}),
        )
        .await?;
        session.info.status = if paused { "paused" } else { "ready" }.into();
        session.last_call = now();
        Ok(())
    }
    pub async fn destroy(&self, id: &str) -> Result<()> {
        let _guard = self.lifecycle.lock().await;
        let mut s = self
            .sessions
            .lock()
            .await
            .remove(id)
            .context("Unknown session")?;
        let _ = s.child.kill().await;
        let _ = s.child.wait().await;
        std::fs::remove_dir_all(&s.dir)
            .context("VM stopped but temporary files could not be removed")?;
        Ok(())
    }
    pub async fn shutdown(&self) {
        self.stopping.store(true, Ordering::SeqCst);
        let ids: Vec<_> = self.sessions.lock().await.keys().cloned().collect();
        for id in ids {
            let _ = self.destroy(&id).await;
        }
    }
    pub async fn maintenance(&self) {
        let data: Vec<_> = self
            .sessions
            .lock()
            .await
            .values()
            .map(|s| {
                (
                    s.info.id.clone(),
                    s.dir.clone(),
                    s.info.pid,
                    s.info.expires_at,
                    s.info.status.clone(),
                    s.info.active_commands,
                    s.last_call,
                    s.idle_mib,
                    s.info.memory.target_mib,
                )
            })
            .collect();
        for (id, dir, pid, expires, status, active, last, idle, target) in data {
            {
                let mut sessions = self.sessions.lock().await;
                if let Some(s) = sessions.get_mut(&id)
                    && let Ok(Some(exit)) = s.child.try_wait()
                {
                    s.info.status = format!(
                        "error: QEMU exited ({exit}); destroy the session to discard its files"
                    );
                }
            }
            if now() >= expires {
                let _ = self.destroy(&id).await;
                continue;
            }
            let stats = qmp::command(&dir.join("qmp.sock"), "query-balloon", json!({}))
                .await
                .ok();
            let actual = stats
                .as_ref()
                .and_then(|s| s["actual"].as_u64())
                .map(|b| b / 1024 / 1024);
            let rss = host_rss(pid).await;
            use std::os::unix::fs::MetadataExt;
            let allocated = std::fs::metadata(dir.join("ram.bin"))
                .ok()
                .map(|m| m.blocks() * 512 / 1024 / 1024);
            if let Some(s) = self.sessions.lock().await.get_mut(&id) {
                s.info.memory.guest_actual_mib = actual;
                s.info.memory.host_rss_mib = rss;
                s.info.memory.ram_file_allocated_mib = allocated;
            }
            // Reclaim only when the guest actually reports enough available memory.
            if status == "ready"
                && active == 0
                && now().saturating_sub(last) >= 60
                && target > idle
                && let Ok(guest) = qmp::command(
                    &dir.join("qmp.sock"),
                    "qom-get",
                    json!({"path":"/machine/peripheral/balloon0","property":"guest-stats"}),
                )
                .await
            {
                let available = guest["stats"]["stat-available-memory"]
                    .as_u64()
                    .unwrap_or(0)
                    / 1024
                    / 1024;
                let current = actual.unwrap_or(target);
                let safe_target = idle
                    .max(current.saturating_sub(available) + 128)
                    .div_ceil(64)
                    * 64;
                if safe_target + 64 <= current {
                    let _ = self.set_budget(&id, safe_target).await;
                }
            }
        }
    }
}
fn qemu_escape(path: &Path) -> String {
    path.to_string_lossy().replace(',', ",,")
}
pub fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\"'\"'"))
}
fn find_firmware() -> Result<PathBuf> {
    if let Some(p) = std::env::var_os("OPENVM_UEFI") {
        let p = PathBuf::from(p);
        ensure!(p.is_file(), "OPENVM_UEFI does not exist");
        return Ok(p);
    }
    for p in [
        "/opt/homebrew/share/qemu/edk2-aarch64-code.fd",
        "/usr/local/share/qemu/edk2-aarch64-code.fd",
        "/usr/share/qemu/edk2-aarch64-code.fd",
        "/usr/share/AAVMF/AAVMF_CODE.fd",
    ] {
        if Path::new(p).is_file() {
            return Ok(p.into());
        }
    }
    bail!("AArch64 UEFI firmware not found; set OPENVM_UEFI")
}
fn ssh_command(dir: &Path, port: u16) -> Command {
    let mut c = Command::new("ssh");
    c.args([
        "-T",
        "-o",
        "BatchMode=yes",
        "-o",
        "ConnectTimeout=3",
        "-o",
        "ConnectionAttempts=1",
        "-o",
        "IdentitiesOnly=yes",
        "-o",
        "StrictHostKeyChecking=accept-new",
        "-o",
        "LogLevel=ERROR",
        "-o",
    ])
    .arg(format!(
        "UserKnownHostsFile={}",
        dir.join("known_hosts").display()
    ))
    .arg("-i")
    .arg(dir.join("id_ed25519"))
    .arg("-p")
    .arg(port.to_string())
    .arg("ubuntu@127.0.0.1")
    .stdin(Stdio::null())
    .kill_on_drop(true);
    c
}
async fn run(command: &mut Command) -> Result<()> {
    let out = command.output().await?;
    ensure!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}
async fn bounded_read(mut reader: impl tokio::io::AsyncRead + Unpin) -> Result<(String, bool)> {
    let mut bytes = Vec::new();
    let mut buffer = [0; 8192];
    let mut truncated = false;
    loop {
        let n = reader.read(&mut buffer).await?;
        if n == 0 {
            break;
        }
        let keep = n.min((1024 * 1024usize).saturating_sub(bytes.len()));
        bytes.extend_from_slice(&buffer[..keep]);
        truncated |= keep < n;
    }
    Ok((String::from_utf8_lossy(&bytes).into_owned(), truncated))
}
async fn host_rss(pid: u32) -> Option<u64> {
    let out = Command::new("ps")
        .args(["-o", "rss=", "-p", &pid.to_string()])
        .output()
        .await
        .ok()?;
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<u64>()
        .ok()
        .map(|k| k / 1024)
}
