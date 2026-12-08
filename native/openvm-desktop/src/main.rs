use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use openvm_core::{api, types::*};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, VecDeque},
    process::{Child, Command},
    sync::mpsc,
    time::Duration,
};
const BG: Color32 = Color32::from_rgb(16, 17, 19);
const PANEL: Color32 = Color32::from_rgb(28, 30, 35);
const BORDER: Color32 = Color32::from_rgb(48, 50, 56);
const TEXT: Color32 = Color32::from_rgb(238, 239, 242);
const MUTED: Color32 = Color32::from_rgb(165, 170, 182);
const ACCENT: Color32 = Color32::from_rgb(192, 209, 255);
#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    panel: Color32,
    muted: Color32,
    accent: Color32,
    border: Color32,
    success: Color32,
}
fn theme_palette(theme: egui::Theme) -> Palette {
    match theme {
        egui::Theme::Dark => Palette {
            bg: BG,
            panel: PANEL,
            muted: MUTED,
            accent: ACCENT,
            border: BORDER,
            success: Color32::from_rgb(105, 201, 155),
        },
        egui::Theme::Light => Palette {
            bg: Color32::from_rgb(238, 241, 246),
            panel: Color32::WHITE,
            muted: Color32::from_rgb(79, 92, 111),
            accent: Color32::from_rgb(44, 78, 153),
            border: Color32::from_rgb(213, 216, 223),
            success: Color32::from_rgb(22, 114, 72),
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
        style.visuals.window_corner_radius = egui::CornerRadius::same(10);
        style.visuals.menu_corner_radius = egui::CornerRadius::same(8);
        for widget in [
            &mut style.visuals.widgets.noninteractive,
            &mut style.visuals.widgets.inactive,
            &mut style.visuals.widgets.hovered,
            &mut style.visuals.widgets.active,
            &mut style.visuals.widgets.open,
        ] {
            widget.corner_radius = egui::CornerRadius::same(6);
        }
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 6.0);
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(12.0));
        style
            .text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(11.0));
        style
            .text_styles
            .insert(egui::TextStyle::Monospace, egui::FontId::monospace(12.0));
        style.animation_time = 0.16;
        style.visuals.window_shadow = egui::epaint::Shadow::NONE;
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
    Activity(Vec<Activity>),
    Status(Status),
    Result(&'static str, Option<String>, Result<Value, String>),
    Error(String),
}
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Overview,
    Computers,
    Agents,
    Activity,
    Settings,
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
    pending_desktops: BTreeMap<String, u64>,
    drag_start: Option<(u64, u64)>,
    tab: usize,
    new_computer: bool,
    theme: egui::Theme,
    frame_at: Option<u64>,
    page: Page,
    activity: Vec<Activity>,
    history: BTreeMap<String, VecDeque<(u64, u64)>>,
    activity_available: bool,
    error: Option<String>,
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
        install_fonts(&cc.egui_ctx);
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
                if let Ok(e) = api::endpoint()
                    && let Ok(response) = client
                        .get(format!("{}/v1/activity", e.url))
                        .bearer_auth(e.token)
                        .send()
                    && response.status().is_success()
                    && let Ok(log) = response.json::<Vec<Activity>>()
                {
                    let _ = events.send(Event::Activity(log));
                }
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
            pending_desktops: BTreeMap::new(),
            drag_start: None,
            tab: 0,
            new_computer: false,
            theme,
            frame_at: None,
            page: Page::Overview,
            activity: Vec::new(),
            history: BTreeMap::new(),
            activity_available: false,
            error: None,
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
        self.error = None;
        self.message = match kind {
            "create" => "Preparing Ubuntu… First download: 588 MiB.",
            "skill" => "Installing Codex skill…",
            "desktop" => "Setting up desktop… First use takes a few minutes.",
            _ => "Working…",
        }
        .into();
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
                Event::Activity(log) => {
                    self.activity = log;
                    self.activity_available = true;
                }
                Event::Status(s) => {
                    let timestamp = now();
                    self.pending_desktops.retain(|id, created| {
                        s.sessions
                            .iter()
                            .find(|session| &session.id == id)
                            .map_or(timestamp.saturating_sub(*created) < 30, |session| {
                                matches!(session.status.as_str(), "booting" | "ready")
                            })
                    });
                    self.history
                        .retain(|id, _| s.sessions.iter().any(|session| &session.id == id));
                    for session in &s.sessions {
                        if let Some(rss) = session.memory.host_rss_mib {
                            let history = self.history.entry(session.id.clone()).or_default();
                            if history.back().is_none_or(|(last, _)| timestamp > *last) {
                                history.push_back((timestamp, rss));
                            }
                            while history
                                .front()
                                .is_some_and(|(t, _)| timestamp.saturating_sub(*t) > 60)
                            {
                                history.pop_front();
                            }
                        }
                    }
                    if self.selected.as_ref().is_none_or(|id| {
                        !s.sessions.iter().any(|s| &s.id == id)
                            && !self.pending_desktops.contains_key(id)
                    }) {
                        self.selected = s.sessions.first().map(|s| s.id.clone());
                        self.texture = None;
                        self.desktop_open = false;
                        self.frame_at = None;
                    }
                    self.status = Some(s);
                    let ready_id = self.status.as_ref().and_then(|status| {
                        self.pending_desktops
                            .keys()
                            .find(|id| {
                                status
                                    .sessions
                                    .iter()
                                    .any(|session| &session.id == *id && session.status == "ready")
                            })
                            .cloned()
                    });
                    if !self.busy
                        && let Some(id) = ready_id
                    {
                        self.pending_desktops.remove(&id);
                        self.action(
                            reqwest::Method::POST,
                            format!("/v1/sessions/{id}/desktop"),
                            None,
                            "desktop",
                        );
                    }
                }
                Event::Error(e) => {
                    self.status = None;
                    self.message = e.clone();
                    self.error = Some(e);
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
                            self.message = e.clone();
                            self.error = Some(e);
                            if kind == "exec" {
                                self.output = self.message.clone();
                            }
                        }
                        Ok(v) => {
                            if kind == "destroy"
                                && let Some(id) = &target
                            {
                                self.pending_desktops.remove(id);
                            }
                            if kind == "create" {
                                self.new_computer = false;
                                self.page = Page::Computers;
                                self.tab = 0;
                                self.texture = None;
                                self.selected = v["id"].as_str().map(str::to_string);
                                if let Some(id) = &self.selected {
                                    self.pending_desktops.insert(id.clone(), now());
                                }
                            }
                            if kind == "desktop" {
                                self.desktop_open = false;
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
                                "Skill installed. Use $openvm in your next Codex turn.".into()
                            } else if kind == "destroy" {
                                "Computer discarded.".into()
                            } else {
                                "Done.".into()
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
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!self.busy, egui::Button::new("Refresh frame"))
                .clicked()
            {
                self.action(
                    reqwest::Method::POST,
                    format!("/v1/sessions/{}/screenshot", session.id),
                    None,
                    "frame",
                );
            }
            ui.label(
                RichText::new("Click or drag to interact · Frames update on input")
                    .size(12.0)
                    .color(palette(ui).muted),
            );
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
                    .desired_width((ui.available_width() - 380.0).max(160.0)),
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
            RichText::new("Runs inside Ubuntu. Desktop and terminal share the same files.")
                .size(13.0)
                .color(palette(ui).muted),
        );
        ui.add_space(12.0);
        ui.add(
            egui::TextEdit::multiline(&mut self.command)
                .font(egui::TextStyle::Monospace)
                .desired_width(f32::INFINITY)
                .desired_rows(4),
        );
        ui.add_space(12.0);
        egui::Frame::new()
            .fill(palette(ui).bg)
            .corner_radius(8)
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
    fn begin_computer(&mut self) {
        self.page = Page::Computers;
        self.new_computer = true;
    }
    fn apply_theme(&mut self, ctx: &egui::Context) {
        ctx.set_theme(self.theme);
        let value = json!({"theme": if self.theme == egui::Theme::Dark {"dark"} else {"light"}});
        if let Err(error) = private_dir(&openvm_core::data_dir()).and_then(|_| {
            private_write(
                &openvm_core::data_dir().join("appearance.json"),
                value.to_string().as_bytes(),
            )
        }) {
            self.message = format!("Could not save appearance: {error}");
        }
    }
    fn configuration_view(&mut self, ui: &mut egui::Ui) {
        if ui.button("Back to computers").clicked() {
            self.new_computer = false;
        }
        ui.add_space(16.0);
        heading(
            ui,
            "New computer",
            "A fresh Ubuntu environment for your next task.",
        );
        ui.add_space(20.0);
        surface(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label("Name");
            ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(360.0));
            ui.add_space(12.0);
            ui.label("Memory capacity");
            egui::ComboBox::from_id_salt("new-memory").width(160.0).selected_text(format!("{} MiB", self.memory)).show_ui(ui, |ui| {
                for memory in [768, 1024, 2048, 4096, 8192] { ui.selectable_value(&mut self.memory, memory, format!("{memory} MiB")); }
            });
            ui.add_space(16.0);
            detail_group(ui, "Configuration", &[("Operating system", "Ubuntu 24.04 LTS".into()), ("Processors", "2 virtual CPUs".into()), ("Storage", "12 GiB temporary disk".into()), ("Network", "NAT · Internet enabled".into()), ("Idle RAM floor", "512 MiB".into()), ("Lifetime", "1 hour".into())]);
            if let Some(status) = &self.status {
                if !status.image.message.is_empty() { ui.label(RichText::new(&status.image.message).small().color(palette(ui).muted)); }
                if !status.image.ready && status.image.downloaded_bytes > 0 && let Some(total) = status.image.total_bytes {
                    ui.add(egui::ProgressBar::new(status.image.downloaded_bytes as f32 / total as f32).text(format!("{} / {} MiB", status.image.downloaded_bytes / 1048576, total / 1048576)));
                }
            }
            ui.add_space(12.0);
            if primary(ui, "Create computer", !self.busy && self.status.is_some()).clicked() {
                self.action(reqwest::Method::POST, "/v1/sessions".into(), Some(json!({"name":self.name,"memory_mib":self.memory,"idle_memory_mib":512,"ttl_seconds":3600})), "create");
            }
            if self.busy { ui.label(RichText::new(&self.message).small().color(palette(ui).muted)); }
        });
    }
    fn agent_card(&mut self, ui: &mut egui::Ui) {
        let installed = self
            .status
            .as_ref()
            .is_some_and(|status| status.skill_installed);
        surface(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                outline_icon(ui, Icon::Terminal);
                ui.vertical(|ui| {
                    ui.label(RichText::new("OpenAI Codex").strong());
                    ui.label(
                        RichText::new(if installed {
                            "Skill installed · Desktop and shell access"
                        } else {
                            "Desktop and shell access"
                        })
                        .small()
                        .color(palette(ui).muted),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            !self.busy && self.status.is_some(),
                            egui::Button::new(if installed { "Update skill" } else { "Connect" }),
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
                });
            });
        });
    }
    fn overview_view(&mut self, ui: &mut egui::Ui) {
        heading(
            ui,
            "Your workspace",
            "Disposable computers for you and your AI agents.",
        );
        ui.add_space(20.0);
        let sessions = self
            .status
            .as_ref()
            .map(|status| status.sessions.clone())
            .unwrap_or_default();
        surface(ui).inner_margin(20).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(if sessions.is_empty() {
                            "Create a computer"
                        } else {
                            "Your computers"
                        })
                        .size(20.0)
                        .strong(),
                    );
                    ui.label(
                        RichText::new(if sessions.is_empty() {
                            "A fresh Linux environment, ready when you are."
                        } else {
                            "Pick up where your agent left off."
                        })
                        .color(palette(ui).muted),
                    );
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        if primary(ui, "New computer", !self.busy).clicked() {
                            self.begin_computer();
                        }
                        if ui
                            .button(if sessions.is_empty() {
                                "Configure"
                            } else {
                                "Open workspace"
                            })
                            .clicked()
                        {
                            self.page = Page::Computers;
                            self.new_computer = sessions.is_empty();
                        }
                    });
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    large_cube(ui);
                });
            });
        });
        ui.add_space(24.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Agent connections").size(15.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Manage agents").clicked() {
                    self.page = Page::Agents;
                }
            });
        });
        ui.add_space(8.0);
        self.agent_card(ui);
        ui.add_space(16.0);
        let installed = self.status.as_ref().is_some_and(|s| s.skill_installed);
        ui.columns(3, |columns| {
            metric(
                &mut columns[0],
                "Active computers",
                &sessions.len().to_string(),
            );
            metric(
                &mut columns[1],
                "Codex skill",
                if installed {
                    "Installed"
                } else {
                    "Not installed"
                },
            );
            metric(
                &mut columns[2],
                "Engine status",
                if self.status.is_some() {
                    "Online"
                } else {
                    "Offline"
                },
            );
        });
        if !sessions.is_empty() {
            ui.add_space(24.0);
            ui.label(RichText::new("Recent computers").size(15.0).strong());
            ui.add_space(8.0);
            for session in &sessions {
                self.computer_row(ui, session);
            }
        }
    }
    fn computer_row(&mut self, ui: &mut egui::Ui, session: &SessionInfo) {
        surface(ui).inner_margin(12).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                outline_icon(ui, Icon::Computer);
                ui.vertical(|ui| {
                    ui.label(RichText::new(&session.name).strong());
                    ui.label(
                        RichText::new(format!(
                            "Ubuntu 24.04 LTS · {}",
                            state_label(&session.status)
                        ))
                        .small()
                        .color(palette(ui).muted),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Open").clicked() {
                        self.select_computer(&session.id);
                        self.page = Page::Computers;
                    }
                    ui.label(
                        RichText::new(mib(session.memory.host_rss_mib))
                            .monospace()
                            .color(palette(ui).muted),
                    );
                });
            });
        });
    }
    fn select_computer(&mut self, id: &str) {
        if self.selected.as_deref() != Some(id) {
            self.selected = Some(id.to_string());
            self.texture = None;
            self.frame_at = None;
            self.output.clear();
            self.desktop_open = false;
        }
        self.new_computer = false;
        self.tab = 0;
        if self.texture.is_none()
            && !self.busy
            && self.session().is_some_and(|s| {
                s.status == "ready" && s.desktop_status.as_deref() == Some("ready")
            })
        {
            self.action(
                reqwest::Method::POST,
                format!("/v1/sessions/{id}/screenshot"),
                None,
                "frame",
            );
        }
    }
    fn computers_view(&mut self, ui: &mut egui::Ui) {
        if self.new_computer {
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.configuration_view(ui);
            });
            return;
        }
        let sessions = self
            .status
            .as_ref()
            .map(|s| s.sessions.clone())
            .unwrap_or_default();
        let Some(session) = self.session() else {
            heading(ui, "Computers", "Create a computer to start working.");
            ui.add_space(16.0);
            if primary(ui, "New computer", !self.busy).clicked() {
                self.begin_computer();
            }
            return;
        };
        ui.horizontal(|ui| {
            let mut selected = session.id.clone();
            egui::ComboBox::from_id_salt("computers")
                .width(220.0)
                .selected_text(&session.name)
                .show_ui(ui, |ui| {
                    for computer in &sessions {
                        ui.selectable_value(&mut selected, computer.id.clone(), &computer.name);
                    }
                });
            if selected != session.id {
                self.select_computer(&selected);
            }
            status_dot(ui, &session.status);
            ui.label(
                RichText::new(state_label(&session.status))
                    .small()
                    .color(palette(ui).muted),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled(
                        !self.busy && session.active_commands == 0,
                        egui::Button::new("Discard")
                            .fill(if ui.visuals().dark_mode {
                                Color32::from_rgb(57, 35, 39)
                            } else {
                                Color32::from_rgb(253, 231, 234)
                            })
                            .stroke(Stroke::new(
                                1.0,
                                if ui.visuals().dark_mode {
                                    Color32::from_rgb(97, 55, 63)
                                } else {
                                    Color32::from_rgb(221, 174, 181)
                                },
                            )),
                    )
                    .clicked()
                {
                    self.desktop_open = false;
                    self.texture = None;
                    self.action(
                        reqwest::Method::DELETE,
                        format!("/v1/sessions/{}", session.id),
                        None,
                        "destroy",
                    );
                }
                if matches!(session.status.as_str(), "ready" | "paused")
                    && ui
                        .add_enabled(
                            !self.busy && session.active_commands == 0,
                            egui::Button::new(if session.status == "paused" {
                                "Resume"
                            } else {
                                "Pause"
                            }),
                        )
                        .clicked()
                {
                    self.action(
                        reqwest::Method::POST,
                        format!(
                            "/v1/sessions/{}/{}",
                            session.id,
                            if session.status == "paused" {
                                "resume"
                            } else {
                                "pause"
                            }
                        ),
                        None,
                        "state",
                    );
                }
                if ui
                    .add_enabled(!self.busy, egui::Button::new("New computer"))
                    .clicked()
                {
                    self.begin_computer();
                }
            });
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            for (index, title) in [
                "Desktop",
                "Terminal",
                "Activity",
                "Resources",
                "Configuration",
            ]
            .iter()
            .enumerate()
            {
                if ui.selectable_label(self.tab == index, *title).clicked() {
                    self.tab = index;
                    if index == 0
                        && self.texture.is_none()
                        && !self.busy
                        && session.desktop_status.as_deref() == Some("ready")
                        && session.status == "ready"
                    {
                        self.action(
                            reqwest::Method::POST,
                            format!("/v1/sessions/{}/screenshot", session.id),
                            None,
                            "frame",
                        );
                    }
                }
            }
        });
        ui.add_space(4.0);
        ui.separator();
        ui.add_space(12.0);
        match self.tab {
            0 => {
                if session.status == "paused" {
                    heading(
                        ui,
                        "Computer paused",
                        "Resume to use the desktop or terminal.",
                    );
                } else if session.status == "booting" {
                    heading(
                        ui,
                        "Starting Ubuntu",
                        "Waiting for the computer to finish booting.",
                    );
                    ui.spinner();
                    ui.label(
                        RichText::new(&session.status)
                            .small()
                            .color(palette(ui).muted),
                    );
                } else if session.status != "ready" {
                    heading(
                        ui,
                        "Computer needs attention",
                        "Discard this computer and create a fresh one to retry.",
                    );
                    ui.add_space(12.0);
                    ui.label(&session.status);
                } else if session.desktop_status.as_deref() == Some("ready") {
                    self.desktop_view(ui);
                } else {
                    surface(ui).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        heading(
                            ui,
                            "Ubuntu desktop",
                            if self.busy || session.desktop_status.as_deref() == Some("preparing") {
                                "Setting up the desktop. First use takes a few minutes."
                            } else {
                                "Start a graphical session, or use Terminal right away."
                            },
                        );
                        ui.add_space(12.0);
                        if self.busy || session.desktop_status.as_deref() == Some("preparing") {
                            ui.spinner();
                        } else if primary(ui, "Start desktop", true).clicked() {
                            self.action(
                                reqwest::Method::POST,
                                format!("/v1/sessions/{}/desktop", session.id),
                                None,
                                "desktop",
                            );
                        }
                    });
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    small_stat(ui, "Host RAM", &mib(session.memory.host_rss_mib));
                    ui.separator();
                    small_stat(ui, "Frames", "On demand");
                    ui.separator();
                    small_stat(
                        ui,
                        "Uptime",
                        &elapsed(now().saturating_sub(session.created_at)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if session.desktop_status.as_deref() == Some("ready")
                            && ui
                                .add_enabled(
                                    !self.busy && session.status == "ready",
                                    egui::Button::new("Open window"),
                                )
                                .clicked()
                        {
                            self.show_selected();
                        }
                    });
                });
            }
            1 => {
                self.shell_view(ui, &session);
            }
            2 => {
                self.activity_view(ui, Some(&session.id));
            }
            3 => {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.resources_view(ui, &session);
                });
            }
            _ => {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    heading(
                        ui,
                        "Configuration",
                        "This computer is temporary. Changes are discarded when it ends.",
                    );
                    ui.add_space(16.0);
                    surface(ui).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        detail_group(
                            ui,
                            "System",
                            &[
                                ("Name", session.name.clone()),
                                ("Operating system", "Ubuntu 24.04 LTS".into()),
                                ("Architecture", openvm_core::image::architecture().into()),
                                ("Processors", "2 virtual CPUs".into()),
                                ("Acceleration", session.accelerator.to_uppercase()),
                                ("Capacity", format!("{} MiB", session.memory.configured_mib)),
                                ("Storage", "12 GiB temporary qcow2 overlay".into()),
                                ("Network", "NAT · Internet enabled".into()),
                                ("Host folders", "Not shared".into()),
                                (
                                    "Expires in",
                                    elapsed(session.expires_at.saturating_sub(now())),
                                ),
                                ("Session ID", session.id.clone()),
                            ],
                        );
                    });
                });
            }
        }
    }
    fn resources_view(&mut self, ui: &mut egui::Ui, session: &SessionInfo) {
        heading(
            ui,
            "Virtualization engine",
            "Live measurements from the selected computer.",
        );
        ui.add_space(16.0);
        ui.columns(3, |columns| {
            metric(
                &mut columns[0],
                "Host resident memory",
                &mib(session.memory.host_rss_mib),
            );
            metric(&mut columns[1], "Frame delivery", "On demand");
            metric(
                &mut columns[2],
                "Active operations",
                &session.active_commands.to_string(),
            );
        });
        ui.add_space(16.0);
        surface(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("Host memory · Last 60 seconds").strong());
            ui.add_space(12.0);
            let history = self.history.get(&session.id);
            memory_chart(ui, history);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("60 seconds ago")
                        .small()
                        .color(palette(ui).muted),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new("Now").small().color(palette(ui).muted));
                });
            });
        });
        ui.add_space(16.0);
        self.memory_view(ui, session);
    }
    fn activity_view(&self, ui: &mut egui::Ui, session: Option<&str>) {
        heading(
            ui,
            "Activity",
            "Completed requests from the app, CLI, and agents.",
        );
        ui.add_space(16.0);
        if !self.activity_available {
            ui.label("Activity needs the updated local service. Restart OpenVM to enable it.");
            return;
        }
        let log: Vec<_> = self
            .activity
            .iter()
            .filter(|event| session.is_none_or(|id| event.session_id.as_deref() == Some(id)))
            .collect();
        if log.is_empty() {
            surface(ui).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label("No activity yet.");
                ui.label(
                    RichText::new("Run a command or request a desktop frame to see it here.")
                        .small()
                        .color(palette(ui).muted),
                );
            });
            return;
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for event in log {
                ui.horizontal(|ui| {
                    outline_icon(
                        ui,
                        if event.action.contains("Shell") {
                            Icon::Terminal
                        } else {
                            Icon::Computer
                        },
                    );
                    ui.vertical(|ui| {
                        ui.label(&event.action);
                        ui.label(
                            RichText::new(format!(
                                "{} · {} ms{}",
                                if event.succeeded {
                                    "Completed"
                                } else {
                                    "Failed"
                                },
                                event.elapsed_ms,
                                event
                                    .session_id
                                    .as_ref()
                                    .map(|id| format!(" · {}", &id[..id.len().min(8)]))
                                    .unwrap_or_default()
                            ))
                            .small()
                            .color(palette(ui).muted),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} ago",
                                elapsed(now().saturating_sub(event.timestamp))
                            ))
                            .small()
                            .color(palette(ui).muted),
                        );
                    });
                });
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);
            }
        });
    }
    fn agents_view(&mut self, ui: &mut egui::Ui) {
        heading(ui, "AI agents", "Give Codex a disposable computer.");
        ui.add_space(16.0);
        self.agent_card(ui);
        ui.add_space(20.0);
        surface(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("Session access").size(15.0).strong());
            ui.add_space(8.0);
            detail_group(ui, "Available through the skill", &[("Desktop","Screenshots, mouse, and keyboard".into()),("System","Shell commands and package installation".into()),("Files","Guest filesystem through shell access".into())]);
            ui.label("Use $openvm in your next Codex turn.");
            ui.label(RichText::new("Skill installation is local setup. Live Codex connection state is not tracked.").small().color(palette(ui).muted));
        });
        ui.add_space(20.0);
        if ui.button("View request activity").clicked() {
            self.page = Page::Activity;
        }
    }
    fn settings_view(&mut self, ui: &mut egui::Ui) {
        heading(ui, "Settings", "Appearance and local engine.");
        ui.add_space(16.0);
        surface(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Appearance").strong());
                    ui.label(
                        RichText::new("Saved for your next launch.")
                            .small()
                            .color(palette(ui).muted),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let previous = self.theme;
                    egui::ComboBox::from_id_salt("appearance")
                        .width(120.0)
                        .selected_text(if self.theme == egui::Theme::Dark {
                            "Dark"
                        } else {
                            "Light"
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.theme, egui::Theme::Dark, "Dark");
                            ui.selectable_value(&mut self.theme, egui::Theme::Light, "Light");
                        });
                    if previous != self.theme {
                        self.apply_theme(ui.ctx());
                    }
                });
            });
        });
        ui.add_space(16.0);
        surface(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            detail_group(
                ui,
                "Local engine",
                &[
                    ("Version", env!("CARGO_PKG_VERSION").into()),
                    ("Architecture", openvm_core::image::architecture().into()),
                    (
                        "Runtime data",
                        openvm_core::data_dir().display().to_string(),
                    ),
                    (
                        "Ubuntu image",
                        self.status
                            .as_ref()
                            .map(|s| s.image.message.clone())
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| "Downloaded on first use".into()),
                    ),
                    ("Keyboard", "⌘N New computer · ⌘1–5 Navigation".into()),
                ],
            );
        });
    }
}
impl eframe::App for Desktop {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        theme_palette(self.theme).bg.to_normalized_gamma_f32()
    }
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.collect(ctx);
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) && !self.busy {
            self.begin_computer();
        }
        for (key, page) in [
            (egui::Key::Num1, Page::Overview),
            (egui::Key::Num2, Page::Computers),
            (egui::Key::Num3, Page::Agents),
            (egui::Key::Num4, Page::Activity),
            (egui::Key::Num5, Page::Settings),
        ] {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, key)) {
                self.page = page;
            }
        }
        if self.desktop_open {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        }
    }
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.collect(ui.ctx());
        egui::Panel::top("workspace-toolbar")
            .exact_size(48.0)
            .frame(
                egui::Frame::new()
                    .fill(palette(ui).bg)
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    draw_logo(ui);
                    ui.label(RichText::new("OpenVM").size(16.0).strong());
                    ui.add_space(16.0);
                    for (page, label) in [
                        (Page::Overview, "Overview"),
                        (Page::Computers, "Computers"),
                        (Page::Agents, "AI agents"),
                        (Page::Activity, "Activity"),
                    ] {
                        if ui.selectable_label(self.page == page, label).clicked() {
                            self.page = page;
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .selectable_label(self.page == Page::Settings, "Settings")
                            .clicked()
                        {
                            self.page = Page::Settings;
                        }
                        status_dot(
                            ui,
                            if self.status.is_some() {
                                "ready"
                            } else {
                                "error"
                            },
                        );
                    });
                });
            });
        egui::Panel::bottom("live-status")
            .exact_size(24.0)
            .frame(
                egui::Frame::new()
                    .fill(palette(ui).bg)
                    .inner_margin(egui::Margin::symmetric(16, 4)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let sessions = self.status.as_ref().map(|s| s.sessions.len()).unwrap_or(0);
                    ui.label(
                        RichText::new(if self.status.is_some() {
                            "Engine online"
                        } else {
                            "Engine offline"
                        })
                        .size(11.0)
                        .color(palette(ui).muted),
                    );
                    ui.separator();
                    ui.label(
                        RichText::new(format!("{sessions} computers"))
                            .size(11.0)
                            .color(palette(ui).muted),
                    );
                    if !self.message.is_empty() {
                        ui.separator();
                        ui.add(
                            egui::Label::new(
                                RichText::new(&self.message)
                                    .size(11.0)
                                    .color(palette(ui).muted),
                            )
                            .truncate(),
                        )
                        .on_hover_text(&self.message);
                    }
                });
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(palette(ui).bg).inner_margin(24))
            .show(ui, |ui| {
                if let Some(error) = self.error.clone() {
                    surface(ui).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(error);
                            if ui.small_button("Dismiss").clicked() {
                                self.error = None;
                            }
                        });
                    });
                    ui.add_space(12.0);
                }
                match self.page {
                    Page::Overview => {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            self.overview_view(ui);
                        });
                    }
                    Page::Computers => self.computers_view(ui),
                    Page::Agents => {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            self.agents_view(ui);
                        });
                    }
                    Page::Activity => self.activity_view(ui, None),
                    Page::Settings => {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            self.settings_view(ui);
                        });
                    }
                }
            });
        if self.desktop_open {
            let ctx = ui.ctx().clone();
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("ubuntu-guest"),
                egui::ViewportBuilder::default()
                    .with_title("Ubuntu · OpenVM")
                    .with_inner_size([1080.0, 780.0])
                    .with_min_inner_size([700.0, 500.0]),
                |ui, _| {
                    if ui.input(|i| i.viewport().close_requested()) {
                        self.desktop_open = false;
                    }
                    egui::CentralPanel::default()
                        .frame(egui::Frame::new().fill(palette(ui).bg).inner_margin(12))
                        .show(ui, |ui| {
                            self.desktop_view(ui);
                        });
                },
            );
        }
    }
}
fn surface(ui: &egui::Ui) -> egui::Frame {
    egui::Frame::new()
        .fill(palette(ui).panel)
        .stroke(Stroke::new(1.0, palette(ui).border))
        .corner_radius(8)
        .inner_margin(16)
}
fn primary(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(label).color(palette(ui).bg)).fill(palette(ui).accent),
    )
}
fn heading(ui: &mut egui::Ui, title: &str, description: &str) {
    ui.label(RichText::new(title).size(23.0).strong());
    ui.label(RichText::new(description).color(palette(ui).muted));
}
fn metric(ui: &mut egui::Ui, title: &str, value: &str) {
    surface(ui).inner_margin(12).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new(title).size(11.0).color(palette(ui).muted));
        ui.label(RichText::new(value).size(18.0).strong());
    });
}
fn small_stat(ui: &mut egui::Ui, title: &str, value: &str) {
    ui.label(RichText::new(title).small().color(palette(ui).muted));
    ui.label(RichText::new(value).monospace());
}
fn elapsed(seconds: u64) -> String {
    if seconds < 60 {
        format!("{seconds}s")
    } else {
        format!("{}m {:02}s", seconds / 60, seconds % 60)
    }
}
fn state_label(state: &str) -> &str {
    match state {
        "ready" => "Running",
        "paused" => "Paused",
        "booting" => "Starting",
        _ => "Needs attention",
    }
}
fn status_dot(ui: &mut egui::Ui, state: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
    ui.painter().circle_filled(
        rect.center(),
        3.0,
        if state == "ready" {
            palette(ui).success
        } else {
            palette(ui).muted
        },
    );
}
#[derive(Clone, Copy)]
enum Icon {
    Computer,
    Terminal,
}
fn outline_icon(ui: &mut egui::Ui, icon: Icon) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(24.0, 24.0), egui::Sense::hover());
    let p = ui.painter();
    let center = rect.center();
    let stroke = Stroke::new(1.4, palette(ui).muted);
    p.rect_stroke(
        egui::Rect::from_center_size(center, Vec2::new(18.0, 13.0)),
        2,
        stroke,
        egui::StrokeKind::Inside,
    );
    let pt = |x, y| center + Vec2::new(x, y);
    match icon {
        Icon::Computer => {
            p.line_segment([pt(0.0, 6.5), pt(0.0, 10.0)], stroke);
            p.line_segment([pt(-4.0, 10.0), pt(4.0, 10.0)], stroke);
        }
        Icon::Terminal => {
            p.line_segment([pt(-5.0, -3.0), pt(-2.0, 0.0)], stroke);
            p.line_segment([pt(-2.0, 0.0), pt(-5.0, 3.0)], stroke);
            p.line_segment([pt(1.0, 3.0), pt(5.0, 3.0)], stroke);
        }
    }
}
fn large_cube(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(100.0), egui::Sense::hover());
    let c = rect.center();
    let point = |x, y| c + Vec2::new(x, y);
    for size in [34.0, 23.0] {
        let points = [
            point(0.0, -size),
            point(size * 0.87, -size * 0.5),
            point(size * 0.87, size * 0.5),
            point(0.0, size),
            point(-size * 0.87, size * 0.5),
            point(-size * 0.87, -size * 0.5),
        ];
        for index in 0..6 {
            ui.painter().line_segment(
                [points[index], points[(index + 1) % 6]],
                Stroke::new(
                    1.0,
                    if size > 30.0 {
                        palette(ui).border
                    } else {
                        palette(ui).accent
                    },
                ),
            );
        }
        if size < 30.0 {
            for index in [1, 3, 5] {
                ui.painter()
                    .line_segment([c, points[index]], Stroke::new(1.0, palette(ui).accent));
            }
        }
    }
}
fn memory_chart(ui: &mut egui::Ui, history: Option<&VecDeque<(u64, u64)>>) {
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 160.0), egui::Sense::hover());
    let Some(history) = history.filter(|h| h.len() > 1) else {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "Collecting live memory samples…",
            egui::FontId::proportional(12.0),
            palette(ui).muted,
        );
        return;
    };
    let top = history
        .iter()
        .map(|(_, rss)| *rss)
        .max()
        .unwrap_or(128)
        .max(128)
        .div_ceil(64)
        * 64;
    let area = rect.shrink2(Vec2::new(0.0, 16.0));
    for fraction in [0.0, 0.5, 1.0] {
        let y = area.bottom() - area.height() * fraction;
        ui.painter().line_segment(
            [egui::pos2(area.left(), y), egui::pos2(area.right(), y)],
            Stroke::new(1.0, palette(ui).border),
        );
    }
    ui.painter().text(
        rect.left_top(),
        egui::Align2::LEFT_TOP,
        format!("{top} MiB"),
        egui::FontId::monospace(10.0),
        palette(ui).muted,
    );
    let timestamp = now();
    let points: Vec<_> = history
        .iter()
        .map(|(time, rss)| {
            egui::pos2(
                area.right() - timestamp.saturating_sub(*time).min(60) as f32 / 60.0 * area.width(),
                area.bottom() - *rss as f32 / top as f32 * area.height(),
            )
        })
        .collect();
    ui.painter().add(egui::Shape::line(
        points,
        Stroke::new(1.6, palette(ui).accent),
    ));
}
fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "Inter".into(),
        egui::FontData::from_static(include_bytes!("../../../assets/fonts/Inter.ttf")).into(),
    );
    fonts
        .families
        .get_mut(&egui::FontFamily::Proportional)
        .unwrap()
        .insert(0, "Inter".into());
    #[cfg(target_os = "macos")]
    if let Ok(bytes) = std::fs::read("/System/Library/Fonts/SFNS.ttf") {
        fonts
            .font_data
            .insert("SF Pro".into(), egui::FontData::from_owned(bytes).into());
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .unwrap()
            .insert(0, "SF Pro".into());
    }
    fonts.font_data.insert(
        "JetBrains Mono".into(),
        egui::FontData::from_static(include_bytes!(
            "../../../assets/fonts/JetBrainsMono-Regular.ttf"
        ))
        .into(),
    );
    fonts
        .families
        .get_mut(&egui::FontFamily::Monospace)
        .unwrap()
        .insert(0, "JetBrains Mono".into());
    ctx.set_fonts(fonts);
}

fn detail_group(ui: &mut egui::Ui, title: &str, rows: &[(&str, String)]) {
    ui.label(RichText::new(title).size(16.0).strong());
    ui.add_space(8.0);
    egui::Grid::new(title)
        .num_columns(2)
        .spacing([20.0, 8.0])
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
        ui.painter().line_segment(
            [p(a), p(b)],
            Stroke::new(1.4, Color32::from_rgb(153, 192, 255)),
        );
    }
}
