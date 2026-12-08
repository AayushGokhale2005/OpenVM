use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Serialize, Deserialize)]
pub struct CreateSession {
    #[serde(default = "default_name")]
    pub name: String,
    #[serde(default = "default_memory")]
    pub memory_mib: u64,
    #[serde(default = "default_idle")]
    pub idle_memory_mib: u64,
    #[serde(default = "default_ttl")]
    pub ttl_seconds: u64,
}
fn default_name() -> String {
    "Ubuntu workspace".into()
}
fn default_memory() -> u64 {
    1024
}
fn default_idle() -> u64 {
    512
}
fn default_ttl() -> u64 {
    3600
}
impl Default for CreateSession {
    fn default() -> Self {
        Self {
            name: default_name(),
            memory_mib: default_memory(),
            idle_memory_mib: default_idle(),
            ttl_seconds: default_ttl(),
        }
    }
}
impl CreateSession {
    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            (768..=8192).contains(&self.memory_mib),
            "Active RAM must be 768–8192 MiB"
        );
        anyhow::ensure!(
            (512..=self.memory_mib).contains(&self.idle_memory_mib),
            "Idle RAM must be 512 MiB or greater and no larger than active RAM"
        );
        anyhow::ensure!(
            (60..=86400).contains(&self.ttl_seconds),
            "Session lifetime must be 60–86400 seconds"
        );
        anyhow::ensure!(self.name.len() <= 80, "Session name is too long");
        Ok(())
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct MemoryStats {
    pub configured_mib: u64,
    pub target_mib: u64,
    pub guest_actual_mib: Option<u64>,
    pub host_rss_mib: Option<u64>,
    pub ram_file_allocated_mib: Option<u64>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    pub id: String,
    pub name: String,
    pub distribution: String,
    pub status: String,
    pub created_at: u64,
    pub expires_at: u64,
    pub ssh_port: u16,
    pub pid: u32,
    pub accelerator: String,
    pub memory: MemoryStats,
    pub active_commands: u64,
    pub desktop_status: Option<String>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct ExecRequest {
    pub command: String,
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,
}
fn default_timeout() -> u64 {
    120
}
#[derive(Clone, Serialize, Deserialize)]
pub struct ExecResult {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: i32,
    pub elapsed_ms: u64,
    pub truncated: bool,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Endpoint {
    pub url: String,
    pub token: String,
    pub pid: u32,
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct ImageStatus {
    pub ready: bool,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub message: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Status {
    pub version: String,
    pub architecture: String,
    pub image: ImageStatus,
    pub sessions: Vec<SessionInfo>,
    pub skill_installed: bool,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Activity {
    pub timestamp: u64,
    pub session_id: Option<String>,
    pub action: String,
    pub succeeded: bool,
    pub elapsed_ms: u64,
}
pub fn data_dir() -> PathBuf {
    std::env::var_os("OPENVM_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".openvm"))
}
pub fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").expect("HOME is required"))
}
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
pub fn private_dir(path: &std::path::Path) -> anyhow::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))?;
    Ok(())
}
pub fn private_write(path: &std::path::Path, bytes: &[u8]) -> anyhow::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .mode(0o600)
        .open(path)?;
    f.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    f.write_all(bytes)?;
    Ok(())
}
