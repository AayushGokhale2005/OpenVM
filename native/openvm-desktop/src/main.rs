use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use openvm_core::{api, types::*};
use serde_json::{Value, json};
use std::{
    process::{Child, Command},
    sync::mpsc,
    time::Duration,
};
const BG: Color32 = Color32::from_rgb(16, 18, 22);
const PANEL: Color32 = Color32::from_rgb(24, 27, 32);
const BORDER: Color32 = Color32::from_rgb(48, 53, 62);
const TEXT: Color32 = Color32::from_rgb(235, 239, 244);
const MUTED: Color32 = Color32::from_rgb(153, 164, 181);
const ACCENT: Color32 = Color32::from_rgb(153, 192, 255);
#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    panel: Color32,
    muted: Color32,
    accent: Color32,
}
fn theme_palette(theme: egui::Theme) -> Palette {
    match theme {
        egui::Theme::Dark => Palette {
            bg: BG,
            panel: PANEL,
            muted: MUTED,
            accent: ACCENT,
        },
        egui::Theme::Light => Palette {
            bg: Color32::from_rgb(238, 241, 246),
            panel: Color32::WHITE,
            muted: Color32::from_rgb(79, 92, 111),
            accent: Color32::from_rgb(34, 84, 160),
        },
    }
}
fn palette(ui: &egui::Ui) -> Palette {
    theme_palette(if ui.visuals().dark_mode {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    })
}
fn configure_themes(ctx: &egui::Context) {
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        let colors = theme_palette(theme);
        let mut style = (*ctx.style_of(theme)).clone();
        style.visuals = if theme == egui::Theme::Dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        style.visuals.panel_fill = colors.bg;
        style.visuals.window_fill = colors.panel;
        style.visuals.override_text_color = Some(if theme == egui::Theme::Dark {
            TEXT
        } else {
            Color32::from_rgb(26, 34, 46)
        });
        style.visuals.weak_text_color = Some(colors.muted);
        style.visuals.hyperlink_color = colors.accent;
        style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(
            1.0,
            if theme == egui::Theme::Dark {
                BORDER
            } else {
                Color32::from_rgb(211, 218, 228)
            },
        );
        style.visuals.selection.bg_fill = if theme == egui::Theme::Dark {
            Color32::from_rgb(48, 70, 103)
        } else {
            Color32::from_rgb(217, 231, 251)
        };
        style.visuals.selection.stroke = Stroke::new(
            1.0,
            if theme == egui::Theme::Dark {
                TEXT
            } else {
                Color32::from_rgb(26, 34, 46)
            },
        );
        style.visuals.window_corner_radius = egui::CornerRadius::same(16);
        style.visuals.menu_corner_radius = egui::CornerRadius::same(12);
        for widget in [
            &mut style.visuals.widgets.noninteractive,
            &mut style.visuals.widgets.inactive,
            &mut style.visuals.widgets.hovered,
            &mut style.visuals.widgets.active,
            &mut style.visuals.widgets.open,
        ] {
            widget.corner_radius = egui::CornerRadius::same(10);
        }
        style.spacing.item_spacing = Vec2::new(12.0, 12.0);
        style.spacing.button_padding = Vec2::new(16.0, 10.0);
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(15.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
        ctx.set_style_of(theme, style);
    }
}
struct Action {
    method: reqwest::Method,
    path: String,
    body: Option<Value>,
    kind: &'static str,
}
enum Event {
    Status(Status),
    Result(&'static str, Option<String>, Result<Value, String>),
    Error(String),
}
struct Desktop {
    tx: mpsc::Sender<Action>,
    rx: mpsc::Receiver<Event>,
    status: Option<Status>,
    selected: Option<String>,
    memory: u64,
    name: String,
    command: String,
    output: String,
    message: String,
    busy: bool,
    owned_daemon: Option<Child>,
    desktop_open: bool,
    texture: Option<egui::TextureHandle>,
    desktop_text: String,
    open_after_ready: bool,
    drag_start: Option<(u64, u64)>,
    tab: usize,
    new_computer: bool,
    theme: egui::Theme,
    frame_at: Option<u64>,
}
fn main() -> eframe::Result<()> {
    let icon = image::load_from_memory(include_bytes!("../../../assets/openvm-icon.png"))
        .expect("bundled OpenVM icon")
        .into_rgba8();
    let icon = egui::IconData {
        width: icon.width(),
        height: icon.height(),
        rgba: icon.into_raw(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("OpenVM")
            .with_icon(icon)
            .with_inner_size([1120.0, 780.0])
            .with_min_inner_size([850.0, 620.0]),

        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "OpenVM",
        options,
        Box::new(|cc| Ok(Box::new(Desktop::new(cc)))),
    )
}
impl Desktop {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_themes(&cc.egui_ctx);
        let theme = std::fs::read(openvm_core::data_dir().join("appearance.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .filter(|v| v["theme"] == "light")
            .map_or(egui::Theme::Dark, |_| egui::Theme::Light);
        cc.egui_ctx.set_theme(theme);
        let (tx, commands) = mpsc::channel::<Action>();
        let (events, rx) = mpsc::channel();
        let mut message = String::new();
        let owned_daemon = match ensure_service() {
            Ok(child) => child,
            Err(e) => {
                message = format!("{e:#}");
                None
            }
        };
        let ctx = cc.egui_ctx.clone();
        std::thread::spawn(move || {
            let client = reqwest::blocking::Client::builder()
                .timeout(Duration::from_secs(3))
                .build()
                .unwrap();
            loop {
                match commands.recv_timeout(Duration::from_secs(2)) {
                    Ok(action) => {
                        let events = events.clone();
                        let ctx = ctx.clone();
                        std::thread::spawn(move || {
                            let target = action.path.split('/').nth(3).map(str::to_string);
                            let result = (|| -> anyhow::Result<Value> {
                                let e = api::endpoint()?;
                                let client = reqwest::blocking::Client::builder()
                                    .timeout(Duration::from_secs(1000))
                                    .build()?;
                                let mut r = client
                                    .request(action.method, format!("{}{}", e.url, action.path))
                                    .bearer_auth(e.token);
                                if let Some(body) = action.body {
                                    r = r.json(&body);
                                }
                                let response = r.send()?;
                                let code = response.status();
                                let data: Value = response.json()?;
                                anyhow::ensure!(
                                    code.is_success(),
                                    "{}",
                                    data["error"].as_str().unwrap_or("OpenVM request failed")
                                );
                                Ok(data)
                            })();
                            let _ = events.send(Event::Result(
                                action.kind,
                                target,
                                result.map_err(|e| format!("{e:#}")),
                            ));
                            ctx.request_repaint();
                        });
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
                let result = (|| -> anyhow::Result<Status> {
                    let e = api::endpoint()?;
                    Ok(client
                        .get(format!("{}/v1/status", e.url))
                        .bearer_auth(e.token)
                        .send()?
                        .error_for_status()?
                        .json()?)
                })();
                let _ = events.send(match result {
                    Ok(s) => Event::Status(s),
                    Err(e) => Event::Error(format!("Service unavailable: {e:#}")),
                });
                ctx.request_repaint();
            }
        });
        Self {
            tx,
            rx,
            status: None,
            selected: None,
            memory: 1024,
            name: "Ubuntu workspace".into(),
            command: "uname -a && cat /etc/os-release".into(),
            output: String::new(),
            message,
            busy: false,
            owned_daemon,
            desktop_open: false,
            texture: None,
            desktop_text: String::new(),
            open_after_ready: false,
            drag_start: None,
            tab: 0,
            new_computer: false,
            theme,
            frame_at: None,
        }
    }
    fn action(
        &mut self,
        method: reqwest::Method,
        path: String,
        body: Option<Value>,
        kind: &'static str,
    ) {
        self.busy = true;
        self.message=match kind{"create"=>"Preparing an actual Ubuntu session. The first launch downloads the verified cloud image.","skill"=>"Installing the OpenVM skill into your local Codex skills folder.","desktop"=>"Installing and starting the real Ubuntu desktop. First setup can take several minutes.",_=>"Request in progress…"}.into();
        if self
            .tx
            .send(Action {
                method,
                path,
                body,
                kind,
            })
            .is_err()
        {
            self.busy = false;
            self.message = "The service worker stopped".into();
        }
    }
    fn collect(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.rx.try_recv() {
            match event {
                Event::Status(s) => {
                    if self
                        .selected
                        .as_ref()
                        .is_none_or(|id| !s.sessions.iter().any(|s| &s.id == id))
                    {
                        self.selected = s.sessions.first().map(|s| s.id.clone());
                        self.texture = None;
                        self.desktop_open = false;
                        self.frame_at = None;
                    }
                    self.status = Some(s);
                    if self.open_after_ready
                        && !self.busy
                        && let Some(session) = self.session()
                        && session.status == "ready"
                    {
                        self.open_after_ready = false;
                        self.action(
                            reqwest::Method::POST,
                            format!("/v1/sessions/{}/desktop", session.id),
                            None,
                            "desktop",
                        );
                    }
                }
                Event::Error(e) => {
                    self.status = None;
                    self.message = e;
                }
                Event::Result(kind, target, result) => {
                    self.busy = false;
                    if matches!(kind, "frame" | "input" | "exec" | "desktop")
                        && target != self.selected
                    {
                        continue;
                    }
                    match result {
                        Err(e) => {
                            self.message = e;
                            if kind == "exec" {
                                self.output = self.message.clone();
                            }
                        }
                        Ok(v) => {
                            if kind == "create" {
                                self.new_computer = false;
                                self.texture = None;
                                self.open_after_ready = true;
                                self.selected = v["id"].as_str().map(str::to_string);
                            }
                            if kind == "desktop" {
                                self.desktop_open = true;
                                if let Some(session) = self.session() {
                                    self.action(
                                        reqwest::Method::POST,
                                        format!("/v1/sessions/{}/screenshot", session.id),
                                        None,
                                        "frame",
                                    );
                                }
                            }
                            if kind == "frame" || kind == "input" {
                                use base64::Engine;
                                if let Some(encoded) = v["image_base64"].as_str() {
                                    match base64::engine::general_purpose::STANDARD
                                        .decode(encoded)
                                        .ok()
                                        .and_then(|bytes| image::load_from_memory(&bytes).ok())
                                    {
                                        Some(image) => {
                                            let rgba = image.to_rgba8();
                                            let pixels = egui::ColorImage::from_rgba_unmultiplied(
                                                [rgba.width() as usize, rgba.height() as usize],
                                                rgba.as_raw(),
                                            );
                                            self.frame_at = Some(now());
                                            self.texture = Some(ctx.load_texture(
                                                "ubuntu-desktop",
                                                pixels,
                                                egui::TextureOptions::LINEAR,
                                            ));
                                        }
                                        None => {
                                            self.message =
                                                "Could not decode the real guest screenshot".into()
                                        }
                                    }
                                }
                            }
                            if kind == "exec" {
                                self.output = format!(
                                    "{}{}\n\nexit {} · {} ms{}",
                                    v["stdout"].as_str().unwrap_or(""),
                                    v["stderr"].as_str().unwrap_or(""),
                                    v["exit_code"],
                                    v["elapsed_ms"],
                                    if v["truncated"] == true {
                                        " · output truncated"
                                    } else {
                                        ""
                                    }
                                );
                            }
                            self.message = if kind == "skill" {
                                "Codex skill installed. Use $openvm in Codex; it becomes available on the next turn. If absent, restart Codex.".into()
                            } else if kind == "destroy" {
                                "Session destroyed. Its disk, SSH keys, and RAM backing files were discarded.".into()
                            } else {
                                "Request completed.".into()
                            };
                        }
                    }
                }
            }
        }
    }
    fn session(&self) -> Option<SessionInfo> {
        self.status
            .as_ref()?
            .sessions
            .iter()
            .find(|s| Some(&s.id) == self.selected.as_ref())
            .cloned()
    }
}
impl Desktop {
    fn desktop_view(&mut self, ui: &mut egui::Ui) {
        let Some(session) = self.session() else {
            ui.label("The session ended.");
            return;
        };
        ui.horizontal(|ui|{
      if ui.add_enabled(!self.busy,egui::Button::new("Refresh frame")).clicked(){self.action(reqwest::Method::POST,format!("/v1/sessions/{}/screenshot",session.id),None,"frame");}
      ui.label(RichText::new("Click, right-click or drag the actual Ubuntu desktop. Frames update after input.").size(12.0).color(palette(ui).muted));
    });
        if let Some(texture) = &self.texture {
            let size = texture.resolution_vec2();
            let scale = (ui.available_width() / size.x)
                .min((ui.available_height() - 90.0).clamp(240.0, 1000.0) / size.y)
                .min(1.0);
            let response = ui.add(
                egui::Image::from_texture(texture)
                    .fit_to_exact_size(size * scale)
                    .sense(egui::Sense::click_and_drag()),
            );
            let coords = |point: egui::Pos2| -> (u64, u64) {
                (
                    ((point.x - response.rect.left()) / response.rect.width() * 1280.0)
                        .clamp(0.0, 1279.0) as u64,
                    ((point.y - response.rect.top()) / response.rect.height() * 800.0)
                        .clamp(0.0, 799.0) as u64,
                )
            };
            if !self.busy
                && let Some(point) = response.interact_pointer_pos()
            {
                let (x, y) = coords(point);
                if response.drag_started() {
                    self.drag_start = Some((x, y));
                }
                if response.drag_stopped() {
                    if let Some((sx, sy)) = self.drag_start.take() {
                        self.action(reqwest::Method::POST,format!("/v1/sessions/{}/input",session.id),Some(json!({"kind":"drag","x":sx,"y":sy,"to_x":x,"to_y":y,"capture":true})),"input");
                    }
                } else if response.clicked() || response.secondary_clicked() {
                    self.action(reqwest::Method::POST,format!("/v1/sessions/{}/input",session.id),Some(json!({"kind":"click","x":x,"y":y,"button":if response.secondary_clicked(){3}else{1},"capture":true})),"input");
                }
            }
        } else {
            ui.label("Fetching the first real Ubuntu desktop frame…");
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.desktop_text)
                    .hint_text("Text to type into Ubuntu")
                    .desired_width(350.0),
            );
            if ui
                .add_enabled(!self.busy, egui::Button::new("Send text"))
                .clicked()
            {
                let text = std::mem::take(&mut self.desktop_text);
                self.action(
                    reqwest::Method::POST,
                    format!("/v1/sessions/{}/input", session.id),
                    Some(json!({"kind":"text","text":text,"capture":true})),
                    "input",
                );
            }
            for (name, key) in [
                ("Enter", "Return"),
                ("Tab", "Tab"),
                ("Esc", "Escape"),
                ("Terminal", "ctrl+alt+t"),
            ] {
                if ui
                    .add_enabled(!self.busy, egui::Button::new(name))
                    .clicked()
                {
                    self.action(
                        reqwest::Method::POST,
                        format!("/v1/sessions/{}/input", session.id),
                        Some(json!({"kind":"key","key":key,"capture":true})),
                        "input",
                    );
                }
            }
        });
    }
}
impl Desktop {
    fn show_selected(&mut self) {
        if let Some(s) = self.session() {
            if s.desktop_status.as_deref() == Some("ready") {
                self.desktop_open = true;
                self.action(
                    reqwest::Method::POST,
                    format!("/v1/sessions/{}/screenshot", s.id),
                    None,
                    "frame",
                );
            } else {
                self.action(
                    reqwest::Method::POST,
                    format!("/v1/sessions/{}/desktop", s.id),
                    None,
                    "desktop",
                );
            }
        }
    }
    fn detail_view(&mut self, ui: &mut egui::Ui, s: &SessionInfo) {
        let right = 270.0;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width((ui.available_width() - right - 28.0).max(260.0));
                detail_group(
                    ui,
                    "General",
                    &[
                        ("Name", s.name.clone()),
                        (
                            "Operating system",
                            format!("Ubuntu 24.04 LTS ({})", openvm_core::image::architecture()),
                        ),
                        ("Session", format!("{}…", &s.id[..8])),
                    ],
                );
                detail_group(
                    ui,
                    "System",
                    &[
                        ("Processors", "2 virtual CPUs".into()),
                        (
                            "Memory capacity",
                            format!("{} MiB", s.memory.configured_mib),
                        ),
                        ("Acceleration", s.accelerator.to_uppercase()),
                        ("Boot state", s.status.clone()),
                    ],
                );
                detail_group(
                    ui,
                    "Storage & network",
                    &[
                        ("Disk", "Temporary qcow2 overlay".into()),
                        ("Network", "NAT · Internet enabled".into()),
                        ("Host sharing", "No shared host folders".into()),
                        (
                            "Lifetime",
                            format!(
                                "{} minutes remaining",
                                s.expires_at.saturating_sub(now()).div_ceil(60)
                            ),
                        ),
                    ],
                );
            });
            ui.add_space(18.0);
            ui.vertical(|ui| {
                ui.set_width(right);
                ui.label(RichText::new("Preview").size(16.0).strong());
                ui.add_space(10.0);
                egui::Frame::new()
                    .fill(Color32::BLACK)
                    .corner_radius(14)
                    .inner_margin(6)
                    .show(ui, |ui| {
                        if let Some(texture) = &self.texture {
                            let size = Vec2::new(right - 12.0, (right - 12.0) * 800.0 / 1280.0);
                            if ui
                                .add(
                                    egui::Image::from_texture(texture)
                                        .fit_to_exact_size(size)
                                        .sense(egui::Sense::click()),
                                )
                                .clicked()
                            {
                                self.tab = 1;
                            }
                        } else {
                            ui.allocate_ui(Vec2::new(right - 12.0, 160.0), |ui| {
                                ui.centered_and_justified(|ui| {
                                    ui.label(
                                        RichText::new("No frame captured").size(13.0).color(MUTED),
                                    );
                                });
                            });
                        }
                    });
                ui.add_space(8.0);
                ui.label(
                    RichText::new(
                        self.frame_at
                            .map(|t| format!("Captured {} seconds ago", now().saturating_sub(t)))
                            .unwrap_or_else(|| "Captured only on request".into()),
                    )
                    .size(12.0)
                    .color(palette(ui).muted),
                );
                if ui
                    .add_enabled(
                        !self.busy && s.desktop_status.as_deref() == Some("ready"),
                        egui::Button::new("Capture preview"),
                    )
                    .clicked()
                {
                    self.action(
                        reqwest::Method::POST,
                        format!("/v1/sessions/{}/screenshot", s.id),
                        None,
                        "frame",
                    );
                }
                ui.add_space(24.0);
                detail_group(
                    ui,
                    "Agent connection",
                    &[
                        (
                            "Codex skill",
                            if self.status.as_ref().is_some_and(|s| s.skill_installed) {
                                "Installed"
                            } else {
                                "Not installed"
                            }
                            .into(),
                        ),
                        ("Interface", "GUI + system commands".into()),
                        ("Access", "Authenticated · loopback".into()),
                    ],
                );
            });
        });
    }
    fn memory_view(&mut self, ui: &mut egui::Ui, s: &SessionInfo) {
        detail_group(
            ui,
            "Memory allocation",
            &[
                (
                    "Configured capacity",
                    format!("{} MiB", s.memory.configured_mib),
                ),
                ("Balloon target", format!("{} MiB", s.memory.target_mib)),
                ("Guest usable memory", mib(s.memory.guest_actual_mib)),
                ("QEMU resident memory", mib(s.memory.host_rss_mib)),
                ("RAM-file disk blocks", mib(s.memory.ram_file_allocated_mib)),
            ],
        );
        ui.add_space(8.0);
        ui.label(RichText::new("On-demand residency").size(17.0).strong());
        ui.add_space(8.0);
        ui.label(RichText::new("RAM is file-backed and non-preallocated. The host manages page residency; the guest balloon requests safe idle reclamation. Configured capacity is not the same as resident RAM or disk allocation.").color(palette(ui).muted));
        ui.add_space(16.0);
        ui.label(RichText::new("Active workloads still need physical RAM. Paging can reduce host residency at the cost of storage I/O and latency.").size(13.0).color(palette(ui).muted));
    }
    fn shell_view(&mut self, ui: &mut egui::Ui, s: &SessionInfo) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Ubuntu shell").size(18.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled(
                        !self.busy && s.status == "ready",
                        egui::Button::new(RichText::new("Run command").color(palette(ui).bg))
                            .fill(palette(ui).accent),
                    )
                    .clicked()
                {
                    self.action(
                        reqwest::Method::POST,
                        format!("/v1/sessions/{}/exec", s.id),
                        Some(json!({"command":self.command,"timeout_seconds":120})),
                        "exec",
                    );
                }
            });
        });
        ui.add_space(8.0);
        ui.label(
            RichText::new(
                "Runs inside the selected Ubuntu VM. Shares its filesystem with the desktop.",
            )
            .size(13.0)
            .color(palette(ui).muted),
        );
        ui.add_space(14.0);
        ui.add(
            egui::TextEdit::multiline(&mut self.command)
                .font(egui::TextStyle::Monospace)
                .desired_width(f32::INFINITY)
                .desired_rows(4),
        );
        ui.add_space(14.0);
        egui::Frame::new()
            .fill(palette(ui).bg)
            .corner_radius(14)
            .inner_margin(16)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if self.output.is_empty() {
                    ui.label(
                        RichText::new("Command output appears here.")
                            .monospace()
                            .color(palette(ui).muted),
                    );
                } else {
                    egui::ScrollArea::vertical()
                        .max_height(320.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut self.output)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_width(f32::INFINITY)
                                    .interactive(false),
                            );
                        });
                }
            });
    }
    fn create_dialog(&mut self, ctx: &egui::Context) {
        if !self.new_computer {
            return;
        }
        let mut open = true;
        egui::Window::new("New Ubuntu computer").open(&mut open).collapsible(false).resizable(false).default_width(440.0).show(ctx,|ui|{
   ui.label(RichText::new("A fresh environment for your next task.").color(palette(ui).muted));ui.add_space(18.0);ui.label("Computer name");ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(400.0));ui.add_space(14.0);
   ui.horizontal(|ui|{ui.label("Memory capacity");egui::ComboBox::from_id_salt("memory").selected_text(format!("{} MiB",self.memory)).show_ui(ui,|ui|{for m in[768,1024,2048,4096]{ui.selectable_value(&mut self.memory,m,format!("{m} MiB"));}});});ui.add_space(16.0);
   ui.label(RichText::new("Ubuntu 24.04 LTS · 2 CPUs · Temporary disk · 1 hour").size(13.0).color(palette(ui).muted));
   if let Some(status)=&self.status{let image=&status.image;if !image.message.is_empty(){ui.add_space(12.0);ui.label(RichText::new(&image.message).size(12.0).color(palette(ui).muted));if !image.ready&&image.downloaded_bytes>0&&let Some(total)=image.total_bytes{ui.add(egui::ProgressBar::new(image.downloaded_bytes as f32/total as f32).text(format!("{} / {} MiB",image.downloaded_bytes/1048576,total/1048576)));}}}
   ui.add_space(18.0);if ui.add_enabled(!self.busy&&self.status.is_some(),egui::Button::new(RichText::new("Launch Ubuntu").color(palette(ui).bg)).fill(palette(ui).accent)).clicked(){self.action(reqwest::Method::POST,"/v1/sessions".into(),Some(json!({"name":self.name,"memory_mib":self.memory,"idle_memory_mib":512,"ttl_seconds":3600})),"create");}
  });
        self.new_computer &= open;
    }
}
impl eframe::App for Desktop {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::from(theme_palette(self.theme).bg).to_array()
    }
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.collect(ctx);
        if self.desktop_open {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.collect(ui.ctx());
        egui::Panel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(palette(ui).bg)
                    .inner_margin(egui::Margin::symmetric(24, 16)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    draw_logo(ui);
                    ui.label(RichText::new("OpenVM").size(22.0).strong());
                    ui.add_space(12.0);

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let previous = self.theme;
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.theme, egui::Theme::Light, "Light");
                            ui.selectable_value(&mut self.theme, egui::Theme::Dark, "Dark");
                        });
                        if previous != self.theme {
                            ui.ctx().set_theme(self.theme);
                            let value = json!({"theme": if self.theme == egui::Theme::Dark {"dark"} else {"light"}});
                            if let Err(error) = private_dir(&openvm_core::data_dir()).and_then(|_| private_write(&openvm_core::data_dir().join("appearance.json"), value.to_string().as_bytes())) {
                                self.message = format!("Could not save appearance: {error}");
                            }
                        }

                        if ui
                            .add_enabled(
                                !self.busy,
                                egui::Button::new("Connect agent to Codex")
                                    .fill(ui.visuals().selection.bg_fill),
                            )
                            .clicked()
                        {
                            self.action(
                                reqwest::Method::POST,
                                "/v1/codex/install".into(),
                                None,
                                "skill",
                            );
                        }
                        ui.label(
                            RichText::new(if self.status.is_some() {
                                "Local host connected"
                            } else {
                                "Connecting…"
                            })
                            .size(12.0)
                            .color(palette(ui).muted),
                        );
                    });
                });
            });
        egui::Panel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(palette(ui).panel)
                    .inner_margin(egui::Margin::symmetric(20, 10)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(if self.message.is_empty() {
                            "Ready"
                        } else {
                            &self.message
                        })
                        .size(12.0)
                        .color(if self.busy {
                            palette(ui).accent
                        } else {
                            palette(ui).muted
                        }),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Rust native · Request-driven frames · Disposable Ubuntu")
                            .size(11.0)
                            .color(palette(ui).muted),
                    );
                });
            });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(palette(ui).panel).corner_radius(16).outer_margin(16).inner_margin(egui::Margin::same(24))).show(ui,|ui|{
   let sessions = self.status.as_ref().map(|s| s.sessions.clone()).unwrap_or_default();
   if !sessions.is_empty() {
    ui.horizontal(|ui| {
     ui.label(RichText::new("Computer").color(palette(ui).muted));
     let mut selected = self.selected.clone();
     egui::ComboBox::from_id_salt("computer-picker")
      .selected_text(self.session().map(|s|s.name).unwrap_or_else(||"Choose computer".into()))
      .width(260.0).show_ui(ui, |ui| {
       for session in &sessions {
        ui.add_enabled_ui(!self.busy, |ui| {ui.selectable_value(&mut selected, Some(session.id.clone()), format!("{} · {}", session.name, session.status));});
       }
      });
     if selected != self.selected {self.selected=selected;self.texture=None;self.desktop_open=false;self.frame_at=None;}
     ui.label(RichText::new(format!("{} local", sessions.len())).size(12.0).color(palette(ui).muted));
    });
    ui.add_space(16.0);
   }
   let session=self.session();let ready=session.as_ref().is_some_and(|s|s.status=="ready");
   ui.horizontal(|ui|{
    if tool_button(ui,"New computer",Tool::New,!self.busy){self.new_computer=true;}
    if tool_button(ui,"Show desktop",Tool::Display,!self.busy&&ready){self.show_selected();}
    if tool_button(ui,"System shell",Tool::Terminal,!self.busy&&ready){self.tab=2;}
    ui.add_space(10.0);ui.separator();ui.add_space(10.0);
    if tool_button(ui,"Discard",Tool::Power,!self.busy&&session.as_ref().is_some_and(|s|s.active_commands==0))&&let Some(s)=&session{self.desktop_open=false;self.texture=None;self.action(reqwest::Method::DELETE,format!("/v1/sessions/{}",s.id),None,"destroy");}
   });
   ui.add_space(12.0);ui.separator();ui.add_space(20.0);
   if let Some(s)=session{
    ui.horizontal(|ui|{ui.label(RichText::new(&s.name).size(25.0).strong());ui.add_space(8.0);ui.label(RichText::new(&s.status).size(12.0).color(if ready{if ui.visuals().dark_mode {Color32::from_rgb(126,202,163)} else {Color32::from_rgb(24,116,69)}}else{palette(ui).muted}));});
    ui.label(RichText::new(format!("Ubuntu 24.04 LTS · {} · {}",s.accelerator.to_uppercase(),if s.desktop_status.as_deref()==Some("preparing"){"Desktop packages are installing"}else{"Disposable computer"})).size(13.0).color(palette(ui).muted));ui.add_space(18.0);
    ui.horizontal(|ui|{for(index,label)in["Details","Console","System","Memory"].iter().enumerate(){if ui.selectable_label(self.tab==index,*label).clicked(){self.tab=index;if index==1&&self.texture.is_none()&&s.desktop_status.as_deref()==Some("ready")&&!self.busy{self.action(reqwest::Method::POST,format!("/v1/sessions/{}/screenshot",s.id),None,"frame");}}}});
    ui.add_space(12.0);ui.separator();ui.add_space(20.0);
    egui::ScrollArea::vertical().show(ui,|ui|{match self.tab{
     0=>self.detail_view(ui,&s),
     1=>{if s.desktop_status.as_deref()==Some("ready"){self.desktop_view(ui);}else{ui.label(RichText::new("The Ubuntu desktop is not open yet.").size(18.0));ui.add_space(12.0);if ui.add_enabled(!self.busy&&ready,egui::Button::new("Open Ubuntu desktop")).clicked(){self.show_selected();}}},
     2=>self.shell_view(ui,&s),
     _=>self.memory_view(ui,&s),
    }});
   }else{
    ui.add_space(38.0);ui.label(RichText::new("Your next computer is one click away.").size(27.0));ui.add_space(14.0);ui.label(RichText::new("Create a fresh Ubuntu environment for your agent. Use its real desktop, run commands, install packages, then discard the session.").color(palette(ui).muted));ui.add_space(24.0);
    if ui.add_enabled(!self.busy,egui::Button::new(RichText::new("Create Ubuntu computer").color(palette(ui).bg)).fill(palette(ui).accent)).clicked(){self.new_computer=true;}
    ui.add_space(36.0);detail_group(ui,"Built for disposable work",&[("Guest","Ubuntu 24.04 LTS".into()),("Interface","Native Rust · no WebView".into()),("Memory","Demand-paged, guest-aware reclamation".into()),("Agent access","Codex skill · GUI + shell".into())]);
   }
  });
        self.create_dialog(ui.ctx());
        if self.desktop_open {
            let ctx = ui.ctx().clone();
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("ubuntu-guest"),
                egui::ViewportBuilder::default()
                    .with_title("Ubuntu · OpenVM")
                    .with_inner_size([1080.0, 780.0])
                    .with_min_inner_size([700.0, 500.0]),
                |ui, _class| {
                    if ui.input(|i| i.viewport().close_requested()) {
                        self.desktop_open = false;
                    }
                    egui::CentralPanel::default()
                        .frame(egui::Frame::new().fill(palette(ui).bg).inner_margin(14))
                        .show(ui, |ui| {
                            self.desktop_view(ui);
                        });
                },
            );
        }
    }
}
#[derive(Clone, Copy)]
enum Tool {
    New,
    Display,
    Terminal,
    Power,
}
fn tool_button(ui: &mut egui::Ui, label: &str, kind: Tool, enabled: bool) -> bool {
    let response = ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(format!("\n{label}")).size(12.0))
            .min_size(Vec2::new(96.0, 64.0))
            .fill(Color32::TRANSPARENT),
    );
    let center = egui::pos2(response.rect.center().x, response.rect.top() + 17.0);
    let color = if !enabled {
        Color32::from_rgb(77, 85, 98)
    } else if matches!(kind, Tool::Power) {
        Color32::from_rgb(213, 145, 145)
    } else {
        palette(ui).accent
    };
    let stroke = Stroke::new(1.8, color);
    let p = ui.painter();
    let point = |x, y| center + Vec2::new(x, y);
    match kind {
        Tool::New => {
            p.circle_stroke(center, 10.0, stroke);
            p.line_segment([point(-5.0, 0.0), point(5.0, 0.0)], stroke);
            p.line_segment([point(0.0, -5.0), point(0.0, 5.0)], stroke);
        }
        Tool::Display => {
            p.rect_stroke(
                egui::Rect::from_center_size(center, Vec2::new(23.0, 16.0)),
                3,
                stroke,
                egui::StrokeKind::Inside,
            );
            p.line_segment([point(0.0, 8.0), point(0.0, 12.0)], stroke);
            p.line_segment([point(-6.0, 12.0), point(6.0, 12.0)], stroke);
        }
        Tool::Terminal => {
            p.rect_stroke(
                egui::Rect::from_center_size(center, Vec2::new(25.0, 19.0)),
                3,
                stroke,
                egui::StrokeKind::Inside,
            );
            p.line_segment([point(-8.0, -4.0), point(-3.0, 0.0)], stroke);
            p.line_segment([point(-3.0, 0.0), point(-8.0, 4.0)], stroke);
            p.line_segment([point(0.0, 4.0), point(6.0, 4.0)], stroke);
        }
        Tool::Power => {
            p.circle_stroke(center, 10.0, stroke);
            p.line_segment([point(-4.0, -4.0), point(4.0, 4.0)], stroke);
            p.line_segment([point(4.0, -4.0), point(-4.0, 4.0)], stroke);
        }
    }
    response.clicked()
}
fn detail_group(ui: &mut egui::Ui, title: &str, rows: &[(&str, String)]) {
    ui.label(RichText::new(title).size(16.0).strong());
    ui.add_space(10.0);
    egui::Grid::new(title)
        .num_columns(2)
        .spacing([20.0, 9.0])
        .show(ui, |ui| {
            for (label, value) in rows {
                ui.label(RichText::new(*label).size(13.0).color(palette(ui).muted));
                ui.label(RichText::new(value).size(13.0));
                ui.end_row();
            }
        });
    ui.add_space(20.0);
    ui.separator();
    ui.add_space(20.0);
}
fn mib(value: Option<u64>) -> String {
    value
        .map(|v| format!("{v} MiB"))
        .unwrap_or_else(|| "Measuring…".into())
}
fn ensure_service() -> anyhow::Result<Option<Child>> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(1))
        .build()?;
    if let Ok(e) = api::endpoint()
        && client
            .get(format!("{}/v1/status", e.url))
            .bearer_auth(e.token)
            .send()
            .is_ok_and(|r| r.status().is_success())
    {
        return Ok(None);
    }
    let cli = std::env::current_exe()?.parent().unwrap().join("openvm");
    anyhow::ensure!(
        cli.is_file(),
        "Build both binaries first: cargo build --workspace"
    );
    private_dir(&data_dir())?;
    let path = format!(
        "/opt/homebrew/bin:/usr/local/bin:{}",
        std::env::var("PATH").unwrap_or_default()
    );
    let child = Command::new(cli)
        .arg("serve")
        .env("PATH", path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::fs::File::create(data_dir().join("service.log"))?)
        .spawn()?;
    Ok(Some(child))
}
impl Drop for Desktop {
    fn drop(&mut self) {
        if let Some(mut child) = self.owned_daemon.take() {
            let _ = Command::new("kill")
                .args(["-INT", &child.id().to_string()])
                .status();
            for _ in 0..50 {
                if child.try_wait().ok().flatten().is_some() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn draw_logo(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(24.0, 28.0), egui::Sense::hover());
    let points = [
        (2.0, 8.0),
        (12.0, 2.0),
        (22.0, 8.0),
        (22.0, 20.0),
        (12.0, 26.0),
        (2.0, 20.0),
        (12.0, 14.0),
    ];
    for (a, b) in [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 4),
        (4, 5),
        (5, 0),
        (0, 6),
        (2, 6),
        (4, 6),
    ] {
        let p = |i: usize| rect.min + Vec2::new(points[i].0, points[i].1);
        ui.painter()
            .line_segment([p(a), p(b)], Stroke::new(1.4, ACCENT));
    }
}
