//! Crater main window: script editor on the left, live 3D viewport in the
//! centre, MCP log at the bottom. Everything that touches geometry goes
//! through the Sculta MCP server.

use crate::mcp::{find_server, McpClient};
use crate::mesh::{load_obj, Mesh};
use crate::viewport::{render, Camera, Raster, RenderSettings, Rgb};
use eframe::egui;
use serde_json::json;

/// Name, yaw (rad), pitch (rad).
const PRESET_VIEWS: &[(&str, f32, f32)] = &[
    ("Iso", 0.7, 0.45),
    ("Front", 0.0, 0.0),
    ("Back", std::f32::consts::PI, 0.0),
    ("Left", std::f32::consts::FRAC_PI_2, 0.0),
    ("Right", -std::f32::consts::FRAC_PI_2, 0.0),
    ("Top", 0.0, 1.5),
    ("Bottom", 0.0, -1.5),
];

const SAMPLES: &[(&str, &str)] = &[
    (
        "Box",
        "part = box(2, 2, 2)\n  | mat(\"steel\", color=(0.7, 0.72, 0.78), metallic=0.6, roughness=0.4)\n",
    ),
    (
        "Cylinder",
        "part = cyl(1, 2.5)\n  | mat(\"copper\", color=(0.85, 0.55, 0.35), metallic=0.8, roughness=0.3)\n",
    ),
    (
        "Flange with holes",
        "flange = box(4, 2, 0.4)\n  | mat(\"brushed_steel\", color=(0.55, 0.68, 0.85), metallic=0.9, roughness=0.25)\n  | cut(cyl(0.5, 1))\n  | cut(cyl(0.25, 1), at=[(-1.2, 0, 0), (1.2, 0, 0)])\n",
    ),
    (
        "Sphere",
        "part = sphere(1.2)\n  | mat(\"clay\", color=(0.8, 0.6, 0.5), roughness=0.8)\n",
    ),
    (
        "Beveled brick",
        "part = box(3, 2, 1)\n  | bevel(all, 0.1)\n",
    ),
];

pub struct App {
    client: Option<McpClient>,
    server_path: String,
    conn_error: Option<String>,
    script: String,
    mesh: Option<Mesh>,
    cam: Camera,
    set: RenderSettings,
    raster: Raster,
    texture: Option<egui::TextureHandle>,
    dirty: bool,
    log: Vec<String>,
    status: String,
    auto_spin: bool,
    /// Object rotation in degrees (X, Y, Z).
    rot_deg: [f32; 3],
    lock_camera: bool,
    export_path: String,
    render_scale: f32,
    model_color: [u8; 3],
    bg_top: [u8; 3],
    bg_bottom: [u8; 3],
    pending_first_eval: bool,
    show_log: bool,
    project_path: String,

    // Render panel state.
    render_format: usize,
    render_view: usize,
    render_size: usize,
    render_mode: usize,
    render_scene: bool,
    render_path: String,
    render_part: String,
    rendered_rgba: Option<Vec<u8>>,
    rendered_size: (usize, usize),
    rendered_texture: Option<egui::TextureHandle>,
    rendered_dirty: bool,
}

impl App {
    pub fn new() -> Self {
        let server_path = find_server()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let export_dir = dirs_temp("crater");
        let mut app = Self {
            client: None,
            server_path,
            conn_error: None,
            script: SAMPLES[2].1.to_string(),
            mesh: None,
            cam: Camera::default(),
            set: RenderSettings::default(),
            raster: Raster::new(32, 32),
            texture: None,
            dirty: true,
            log: Vec::new(),
            status: "Not connected".to_string(),
            auto_spin: false,
            rot_deg: [0.0, 0.0, 0.0],
            lock_camera: false,
            export_path: export_dir.join("crater_export.obj").display().to_string(),
            render_scale: 1.0,
            model_color: [196, 200, 210],
            bg_top: [48, 52, 62],
            bg_bottom: [20, 22, 28],
            pending_first_eval: true,
            show_log: true,
            project_path: default_project_path(),
            render_format: 0,
            render_view: 0,
            render_size: 2,
            render_mode: 0,
            render_scene: true,
            render_path: default_render_path(),
            render_part: String::new(),
            rendered_rgba: None,
            rendered_size: (0, 0),
            rendered_texture: None,
            rendered_dirty: false,
        };
        app.connect();
        app
    }

    fn log_line(&mut self, s: impl Into<String>) {
        self.log.push(s.into());
        if self.log.len() > 400 {
            self.log.drain(0..100);
        }
    }

    fn connect(&mut self) {
        if self.client.is_some() {
            return;
        }
        if self.server_path.is_empty() {
            self.conn_error = Some(
                "sculta-mcp.exe was not found next to crater.exe. Set CRATER_MCP_PATH.".to_string(),
            );
            self.status = "sculta-mcp missing".to_string();
            return;
        }
        match McpClient::spawn(std::path::Path::new(&self.server_path)) {
            Ok(c) => {
                let tools = c.tools.join(", ");
                let server = c.server.clone();
                self.client = Some(c);
                self.conn_error = None;
                self.status = format!("Connected: {server}");
                self.log_line(format!("MCP ready ({server}); tools: {tools}"));
            }
            Err(e) => {
                self.conn_error = Some(e.clone());
                self.status = "MCP connect failed".to_string();
                self.log_line(format!("ERR connect: {e}"));
            }
        }
    }

    fn preview_obj(&self) -> std::path::PathBuf {
        dirs_temp("crater").join("crater_preview.obj")
    }

    fn evaluate(&mut self) {
        self.connect();
        let obj = self.preview_obj();
        let Some(client) = self.client.as_mut() else {
            self.status = "MCP not connected".to_string();
            return;
        };
        let args = json!({
            "code": self.script,
            "strict": true,
            "scene": true,
            "inline": false,
            "out": [obj.display().to_string()],
        });
        let started = std::time::Instant::now();
        match client.call_tool("eval", args) {
            Ok(reply) => {
                let ms = started.elapsed().as_secs_f64() * 1000.0;
                for line in reply.text.lines() {
                    if !line.trim().is_empty() {
                        self.log_line(line.to_string());
                    }
                }
                if reply.is_error {
                    self.status = "Eval failed (see log)".to_string();
                    return;
                }
                match load_obj(&obj) {
                    Ok(mesh) => {
                        self.cam.frame(&mesh);
                        let tris = mesh.triangle_count();
                        self.mesh = Some(mesh);
                        self.dirty = true;
                        self.status = format!("Eval ok in {ms:.0} ms - {tris} triangles");
                    }
                    Err(e) => {
                        self.status = format!("OBJ load failed: {e}");
                        self.log_line(format!("ERR obj: {e}"));
                    }
                }
            }
            Err(e) => {
                self.status = format!("Eval error: {e}");
                self.log_line(format!("ERR eval: {e}"));
                self.client = None;
            }
        }
    }

    fn export(&mut self, path: &str) {
        self.connect();
        let Some(client) = self.client.as_mut() else {
            self.status = "MCP not connected".to_string();
            return;
        };
        if path.trim().is_empty() {
            self.status = "Set an export path first".to_string();
            return;
        }
        let args = json!({ "path": path.trim(), "scene": true, "inline": false });
        match client.call_tool("export", args) {
            Ok(reply) => {
                for line in reply.text.lines() {
                    if !line.trim().is_empty() {
                        self.log_line(line.to_string());
                    }
                }
                self.status = if reply.is_error {
                    "Export failed (see log)".to_string()
                } else {
                    format!("Exported {path}")
                };
            }
            Err(e) => {
                self.status = format!("Export error: {e}");
                self.log_line(format!("ERR export: {e}"));
            }
        }
    }

    /// Whole project (script + camera + look) in one JSON file with a .ctr suffix.
    pub fn save_project(&mut self) {
        let path = std::path::PathBuf::from(self.project_path.trim());
        let path = if path.extension().is_none() {
            path.with_extension("ctr")
        } else {
            path
        };
        let doc = json!({
            "format": "crater-project",
            "version": 1,
            "script": self.script,
            "camera": {
                "yaw": self.cam.yaw,
                "pitch": self.cam.pitch,
                "dist": self.cam.dist,
                "fov": self.cam.fov_deg,
                "locked": self.lock_camera,
            },
            "object_rotation_deg": self.rot_deg,
            "auto_spin": self.auto_spin,
            "display": {
                "grid": self.set.grid,
                "wireframe": self.set.wireframe,
                "smooth": self.set.smooth,
                "render_scale": self.render_scale,
                "model_color": self.model_color,
                "bg_top": self.bg_top,
                "bg_bottom": self.bg_bottom,
            },
            "export_path": self.export_path,
        });
        let text = serde_json::to_string_pretty(&doc).unwrap_or_default();
        self.project_path = path.display().to_string();
        match std::fs::write(&path, text) {
            Ok(()) => {
                self.status = format!("Saved {}", path.display());
                self.log_line(format!("saved project {}", path.display()));
            }
            Err(e) => {
                self.status = format!("Save failed: {e}");
                self.log_line(format!("ERR save: {e}"));
            }
        }
    }

    pub fn open_project(&mut self) {
        let path = std::path::PathBuf::from(self.project_path.trim());
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                self.status = format!("Open failed: {e}");
                self.log_line(format!("ERR open: {e}"));
                return;
            }
        };
        let doc: serde_json::Value = match serde_json::from_str(&text) {
            Ok(v) => v,
            Err(e) => {
                self.status = format!("Not a Crater project: {e}");
                return;
            }
        };
        if doc["format"].as_str() != Some("crater-project") {
            self.status = "Not a Crater project (.ctr)".to_string();
            return;
        }
        if let Some(s) = doc["script"].as_str() {
            self.script = s.to_string();
        }
        let num = |v: &serde_json::Value, key: &str, d: f64| v[key].as_f64().unwrap_or(d) as f32;
        let cam = &doc["camera"];
        self.cam.yaw = num(cam, "yaw", self.cam.yaw as f64);
        self.cam.pitch = num(cam, "pitch", self.cam.pitch as f64);
        self.cam.dist = num(cam, "dist", self.cam.dist as f64);
        self.cam.fov_deg = num(cam, "fov", self.cam.fov_deg as f64);
        self.lock_camera = cam["locked"].as_bool().unwrap_or(false);
        if let Some(arr) = doc["object_rotation_deg"].as_array() {
            for (i, v) in arr.iter().take(3).enumerate() {
                self.rot_deg[i] = v.as_f64().unwrap_or(0.0) as f32;
            }
        }
        self.auto_spin = doc["auto_spin"].as_bool().unwrap_or(false);
        let d = &doc["display"];
        self.set.grid = d["grid"].as_bool().unwrap_or(true);
        self.set.wireframe = d["wireframe"].as_bool().unwrap_or(false);
        self.set.smooth = d["smooth"].as_bool().unwrap_or(false);
        self.render_scale = num(d, "render_scale", 1.0).clamp(0.4, 1.5);
        let colour = |v: &serde_json::Value, d: [u8; 3]| -> [u8; 3] {
            match v.as_array() {
                Some(a) if a.len() >= 3 => [
                    a[0].as_u64().unwrap_or(d[0] as u64) as u8,
                    a[1].as_u64().unwrap_or(d[1] as u64) as u8,
                    a[2].as_u64().unwrap_or(d[2] as u64) as u8,
                ],
                _ => d,
            }
        };
        self.model_color = colour(&d["model_color"], self.model_color);
        self.bg_top = colour(&d["bg_top"], self.bg_top);
        self.bg_bottom = colour(&d["bg_bottom"], self.bg_bottom);
        if let Some(p) = doc["export_path"].as_str() {
            self.export_path = p.to_string();
        }
        self.status = format!("Opened {}", path.display());
        self.log_line(format!("opened project {}", path.display()));
        self.dirty = true;
        self.evaluate();
    }

    /// Render the current scene to an image file through the MCP server and show
    /// the result in the panel. The server does the actual drawing (zero-GPU).
    fn render_now(&mut self) {
        self.connect();
        let Some(client) = self.client.as_mut() else {
            self.status = "MCP not connected".to_string();
            return;
        };
        let path = self.render_path.trim().to_string();
        if path.is_empty() {
            self.status = "Set a render path first".to_string();
            return;
        }
        let format = RENDER_FORMATS[self.render_format];
        let view = RENDER_VIEWS[self.render_view];
        let size = RENDER_SIZES[self.render_size];
        let mode = RENDER_MODES[self.render_mode];
        let mut args = serde_json::json!({
            "path": path,
            "inline": true,
            "size": size,
            "view": view,
            "mode": mode,
        });
        if self.render_scene {
            args["scene"] = serde_json::json!(true);
        } else {
            let part = self.render_part.trim();
            if !part.is_empty() {
                args["part"] = serde_json::json!(part);
            } else {
                args["scene"] = serde_json::json!(true);
            }
        }
        // SVG is a blueprint export: drop the raster-only arguments.
        if format == "svg" {
            args = serde_json::json!({
                "path": path,
                "scene": self.render_scene || self.render_part.trim().is_empty(),
                "inline": false,
            });
            if !self.render_scene && !self.render_part.trim().is_empty() {
                args["part"] = serde_json::json!(self.render_part.trim());
            }
        }
        let started = std::time::Instant::now();
        match client.call_tool("export", args) {
            Ok(reply) => {
                for line in reply.text.lines() {
                    if !line.trim().is_empty() {
                        self.log_line(line.to_string());
                    }
                }
                if reply.is_error {
                    self.status = "Render failed (see log)".to_string();
                    return;
                }
                self.status = format!(
                    "Rendered {} in {:.0} ms",
                    path,
                    started.elapsed().as_secs_f64() * 1000.0
                );
                // Show the rendered PNG in the panel if the server sent it.
                if let Some(bytes) = reply.png {
                    self.decode_rendered(&bytes);
                } else if format == "png" {
                    if let Ok(data) = std::fs::read(&path) {
                        self.decode_rendered(&data);
                    }
                }
            }
            Err(e) => {
                self.status = format!("Render error: {e}");
                self.log_line(format!("ERR render: {e}"));
            }
        }
    }

    fn decode_rendered(&mut self, bytes: &[u8]) {
        // Decode a PNG into RGBA so the panel can upload it as a texture.
        let Ok(mut reader) = png::Decoder::new(std::io::Cursor::new(bytes)).read_info() else {
            return;
        };
        let mut buf = vec![0; reader.output_buffer_size()];
        let Ok(info) = reader.next_frame(&mut buf) else {
            return;
        };
        if info.color_type != png::ColorType::Rgba {
            return;
        }
        buf.truncate(info.width as usize * info.height as usize * 4);
        self.rendered_rgba = Some(buf);
        self.rendered_size = (info.width as usize, info.height as usize);
        self.rendered_dirty = true;
    }

    fn side_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("controls")
            .resizable(true)
            .default_width(300.0)
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.strong("Crater");
                    ui.label(egui::RichText::new("Sculta MCP viewport").weak().small());
                });
                ui.separator();

                let mut changed = false;

                // Script
                egui::CollapsingHeader::new("Script (Sculta-Pipe)")
                    .default_open(true)
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_source("script_scroll")
                            .max_height(120.0)
                            .show(ui, |ui| {
                                ui.add(
                                    egui::TextEdit::multiline(&mut self.script)
                                        .code_editor()
                                        .desired_rows(6)
                                        .desired_width(f32::INFINITY),
                                );
                            });
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Evaluate").clicked() {
                                self.evaluate();
                            }
                            egui::ComboBox::from_id_source("samples")
                                .selected_text("Samples")
                                .show_ui(ui, |ui| {
                                    for (name, code) in SAMPLES {
                                        if ui.selectable_label(false, *name).clicked() {
                                            self.script = (*code).to_string();
                                            self.dirty = true;
                                        }
                                    }
                                });
                        });
                    });

                // Camera
                egui::CollapsingHeader::new("Camera")
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            changed |= ui
                                .checkbox(&mut self.lock_camera, "Fix camera position")
                                .changed();
                            if self.lock_camera {
                                ui.label(egui::RichText::new("locked").weak().small());
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            for (name, yaw, pitch) in PRESET_VIEWS {
                                if ui.small_button(*name).clicked() {
                                    self.cam.yaw = *yaw;
                                    self.cam.pitch = *pitch;
                                    changed = true;
                                }
                            }
                        });
                        if ui.button("Frame model").clicked() {
                            if let Some(m) = &self.mesh {
                                self.cam.frame(m);
                            }
                            changed = true;
                        }
                        ui.add_enabled_ui(!self.lock_camera, |ui| {
                            changed |= ui
                                .add(egui::Slider::new(&mut self.cam.yaw, -6.3..=6.3).text("yaw"))
                                .changed();
                            changed |= ui
                                .add(egui::Slider::new(&mut self.cam.pitch, -1.5..=1.5).text("pitch"))
                                .changed();
                            changed |= ui
                                .add(egui::Slider::new(&mut self.cam.dist, 0.2..=200.0).text("distance"))
                                .changed();
                            changed |= ui
                                .add(egui::Slider::new(&mut self.cam.fov_deg, 15.0..=90.0).text("fov"))
                                .changed();
                        });
                    });

                // Object rotation
                egui::CollapsingHeader::new("Object rotation")
                    .default_open(true)
                    .show(ui, |ui| {
                        for (i, axis) in ["Rotate X", "Rotate Y", "Rotate Z"].iter().enumerate() {
                            changed |= ui
                                .add(egui::Slider::new(&mut self.rot_deg[i], -180.0..=180.0).text(*axis))
                                .changed();
                        }
                        ui.horizontal(|ui| {
                            if ui.button("Reset rotation").clicked() {
                                self.rot_deg = [0.0, 0.0, 0.0];
                                changed = true;
                            }
                            changed |= ui.checkbox(&mut self.auto_spin, "Auto spin Y").changed();
                        });
                    });

                // Display
                egui::CollapsingHeader::new("Display")
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            changed |= ui.checkbox(&mut self.set.grid, "Grid").changed();
                            changed |= ui.checkbox(&mut self.set.wireframe, "Wire").changed();
                            changed |= ui.checkbox(&mut self.set.smooth, "Smooth").changed();
                        });
                        ui.add(
                            egui::Slider::new(&mut self.render_scale, 0.4..=1.5).text("render scale"),
                        );
                    });

                // Colours
                egui::CollapsingHeader::new("Colours")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Model");
                            if ui.color_edit_button_srgb(&mut self.model_color).changed() {
                                changed = true;
                            }
                            ui.label("Sky");
                            if ui.color_edit_button_srgb(&mut self.bg_top).changed() {
                                changed = true;
                            }
                            if ui.color_edit_button_srgb(&mut self.bg_bottom).changed() {
                                changed = true;
                            }
                        });
                    });

                // Render
                egui::CollapsingHeader::new("Render (via MCP)")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.render_path)
                                .desired_width(f32::INFINITY)
                                .hint_text("C:\\path\\render.png"),
                        );
                        ui.horizontal(|ui| {
                            ui.label("Format");
                            egui::ComboBox::from_id_source("render_format")
                                .selected_text(RENDER_FORMATS[self.render_format])
                                .show_ui(ui, |ui| {
                                    for (i, n) in RENDER_FORMATS.iter().enumerate() {
                                        if ui.selectable_value(&mut self.render_format, i, *n).changed() {
                                            self.dirty = true;
                                        }
                                    }
                                });
                            ui.label("View");
                            egui::ComboBox::from_id_source("render_view")
                                .selected_text(RENDER_VIEWS[self.render_view])
                                .show_ui(ui, |ui| {
                                    for (i, n) in RENDER_VIEWS.iter().enumerate() {
                                        ui.selectable_value(&mut self.render_view, i, *n);
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.label("Size");
                            egui::ComboBox::from_id_source("render_size")
                                .selected_text(format!("{} px", RENDER_SIZES[self.render_size]))
                                .show_ui(ui, |ui| {
                                    for (i, n) in RENDER_SIZES.iter().enumerate() {
                                        ui.selectable_value(&mut self.render_size, i, format!("{} px", n));
                                    }
                                });
                            ui.label("Mode");
                            egui::ComboBox::from_id_source("render_mode")
                                .selected_text(RENDER_MODES[self.render_mode])
                                .show_ui(ui, |ui| {
                                    for (i, n) in RENDER_MODES.iter().enumerate() {
                                        ui.selectable_value(&mut self.render_mode, i, *n);
                                    }
                                });
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.render_scene, "Whole scene");
                            if !self.render_scene {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.render_part)
                                        .desired_width(90.0)
                                        .hint_text("part name"),
                                );
                            }
                        });
                        ui.horizontal(|ui| {
                            if ui.button("Render").clicked() {
                                self.render_now();
                            }
                        });
                        if self.rendered_dirty {
                            if let Some(rgba) = &self.rendered_rgba {
                                let (w, h) = self.rendered_size;
                                let image = egui::ColorImage::from_rgba_unmultiplied([w, h], rgba);
                                match &mut self.rendered_texture {
                                    Some(t) => t.set(image, egui::TextureOptions::LINEAR),
                                    None => {
                                        self.rendered_texture =
                                            Some(ctx.load_texture("crater-rendered", image, egui::TextureOptions::LINEAR))
                                    }
                                }
                            }
                            self.rendered_dirty = false;
                        }
                        if let Some(tex) = &self.rendered_texture {
                            let (w, h) = self.rendered_size;
                            if w > 0 && h > 0 {
                                let scale = (260.0 / w.max(1) as f32).min(1.0);
                                let size = egui::vec2(w as f32 * scale, h as f32 * scale);
                                ui.add(egui::Image::new((tex.id(), size)));
                                ui.label(egui::RichText::new(format!("{} x {}", w, h)).small().weak());
                            }
                        }
                    });

                // Export
                egui::CollapsingHeader::new("Export (via MCP)")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.export_path)
                                .desired_width(f32::INFINITY)
                                .hint_text("C:\\path\\model.obj"),
                        );
                        ui.horizontal_wrapped(|ui| {
                            for ext in ["obj", "stl", "glb", "3mf", "step", "png"] {
                                if ui.button(ext.to_uppercase()).clicked() {
                                    let p = with_ext(&self.export_path, ext);
                                    self.export(&p);
                                }
                            }
                        });
                    });

                // Project
                egui::CollapsingHeader::new("Project (.ctr)")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.project_path)
                                .desired_width(f32::INFINITY)
                                .hint_text("C:\\path\\model.ctr"),
                        );
                        ui.horizontal(|ui| {
                            if ui.button("Save .ctr").clicked() {
                                self.save_project();
                            }
                            if ui.button("Open .ctr").clicked() {
                                self.open_project();
                            }
                        });
                    });

                // Server
                egui::CollapsingHeader::new("Server")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.server_path)
                                .desired_width(f32::INFINITY)
                                .hint_text("path to sculta-mcp.exe"),
                        );
                        ui.horizontal(|ui| {
                            if ui.button("Reconnect").clicked() {
                                self.client = None;
                                self.connect();
                            }
                            ui.label(egui::RichText::new(&self.status).small());
                        });
                        if let Some(err) = &self.conn_error {
                            ui.colored_label(egui::Color32::from_rgb(220, 120, 110), err);
                        }
                    });

                if changed {
                    self.dirty = true;
                }
            });
    }

    fn log_panel(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("log")
            .resizable(true)
            .default_height(140.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.show_log, "MCP log");
                    ui.label(egui::RichText::new(&self.status).small());
                });
                if self.show_log {
                    egui::ScrollArea::vertical()
                        .stick_to_bottom(true)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for line in &self.log {
                                ui.label(egui::RichText::new(line).monospace().small());
                            }
                        });
                }
            });
    }

    fn viewport(&mut self, ui: &mut egui::Ui) {
        let size = ui.available_size();
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());

        if !self.lock_camera {
            if resp.dragged() {
                let d = resp.drag_delta();
                if resp.dragged_by(egui::PointerButton::Primary) {
                    self.cam.orbit(d.x, d.y);
                } else {
                    self.cam.pan(d.x, d.y);
                }
                self.dirty = true;
            }
            if resp.hovered() {
                let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                if scroll.abs() > 0.0 {
                    let r = self.mesh.as_ref().map(Mesh::radius).unwrap_or(1.0);
                    self.cam.zoom(scroll, r);
                    self.dirty = true;
                }
            }
        }

        if self.dirty || self.auto_spin {
            let ppp = ui.ctx().pixels_per_point() * self.render_scale;
            let w = ((rect.width() * ppp) as usize).clamp(64, 2200);
            let h = ((rect.height() * ppp) as usize).clamp(64, 1600);
            self.raster.resize(w, h);
            self.set.model = Rgb::new(self.model_color[0], self.model_color[1], self.model_color[2]);
            self.set.bg_top = Rgb::new(self.bg_top[0], self.bg_top[1], self.bg_top[2]);
            self.set.bg_bottom = Rgb::new(self.bg_bottom[0], self.bg_bottom[1], self.bg_bottom[2]);

            let empty = Mesh {
                min: crate::mesh::v3(-1.0, -1.0, -1.0),
                max: crate::mesh::v3(1.0, 1.0, 1.0),
                ..Default::default()
            };
            let mesh = self.mesh.as_ref().unwrap_or(&empty);
            self.set.rot = crate::mesh::v3(
                self.rot_deg[0].to_radians(),
                self.rot_deg[1].to_radians(),
                self.rot_deg[2].to_radians(),
            );
            let rgba = render(&mut self.raster, &self.cam, mesh, &self.set);
            let image = egui::ColorImage::from_rgba_unmultiplied([w, h], rgba);
            match &mut self.texture {
                Some(t) => t.set(image, egui::TextureOptions::LINEAR),
                None => {
                    self.texture = Some(ui.ctx().load_texture(
                        "crater-viewport",
                        image,
                        egui::TextureOptions::LINEAR,
                    ))
                }
            }
            self.dirty = false;
        }

        if let Some(tex) = &self.texture {
            ui.painter().image(
                tex.id(),
                rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }

        let hint = match &self.mesh {
            Some(m) if self.lock_camera => format!(
                "{} triangles  -  camera locked (rotate the object to look around)",
                m.triangle_count()
            ),
            Some(m) => format!(
                "{} triangles  -  drag to orbit, right-drag to pan, wheel to zoom",
                m.triangle_count()
            ),
            None => "no geometry yet - press Evaluate".to_string(),
        };
        ui.painter().text(
            rect.left_top() + egui::vec2(10.0, 8.0),
            egui::Align2::LEFT_TOP,
            hint,
            egui::FontId::proportional(12.0),
            egui::Color32::from_rgb(180, 186, 196),
        );
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.pending_first_eval {
            self.pending_first_eval = false;
            self.evaluate();
        }
        if self.auto_spin {
            self.rot_deg[1] += ctx.input(|i| i.stable_dt) * 35.0;
            if self.rot_deg[1] > 180.0 {
                self.rot_deg[1] -= 360.0;
            }
            ctx.request_repaint();
        }
        if self.dirty {
            ctx.request_repaint();
        }

        self.side_panel(ctx);
        self.log_panel(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| self.viewport(ui));
    }
}

/// Headless round-trip check for the `.ctr` project file.
pub fn project_smoke(path: &str) -> Result<(), String> {
    let file = std::path::PathBuf::from(path);
    let mut a = App::new();
    a.project_path = file.display().to_string();
    a.script = "part = box(1, 1, 1)".to_string();
    a.rot_deg = [10.0, 20.0, 30.0];
    a.lock_camera = true;
    a.cam.yaw = 1.25;
    a.set.wireframe = true;
    a.model_color = [1, 2, 3];
    a.save_project();
    if a.status.starts_with("Save failed") {
        return Err(a.status.clone());
    }
    let mut b = App::new();
    b.project_path = file.display().to_string();
    b.script = String::new();
    b.open_project();
    if b.status.starts_with("Open failed") || b.status.starts_with("Not a Crater") {
        return Err(b.status.clone());
    }
    let ok = b.script == "part = box(1, 1, 1)"
        && b.rot_deg == [10.0, 20.0, 30.0]
        && b.lock_camera
        && (b.cam.yaw - 1.25).abs() < 1e-6
        && b.set.wireframe
        && b.model_color == [1, 2, 3];
    if !ok {
        return Err(format!(
            "round-trip mismatch: script={:?} rot={:?} lock={} yaw={} wire={} colour={:?}",
            b.script, b.rot_deg, b.lock_camera, b.cam.yaw, b.set.wireframe, b.model_color
        ));
    }
    println!("ctr round-trip ok: {path}");
    println!("file head:\n{}", std::fs::read_to_string(&file).unwrap_or_default().lines().take(6).collect::<Vec<_>>().join("\n"));
    Ok(())
}

fn default_project_path() -> String {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| dirs_temp("crater"));
    let base = home.join("Documents").join("Crater");
    let _ = std::fs::create_dir_all(&base);
    base.join("project.ctr").display().to_string()
}

const RENDER_FORMATS: &[&str] = &["png", "svg"];
const RENDER_VIEWS: &[&str] = &["iso", "front", "back", "left", "right", "top", "quad"];
const RENDER_SIZES: &[usize] = &[256, 512, 1024, 2048];
const RENDER_MODES: &[&str] = &["shaded", "section", "wire", "scale"];

fn default_render_path() -> String {
    dirs_temp("crater").join("crater_render.png").display().to_string()
}

fn with_ext(path: &str, ext: &str) -> String {
    let p = std::path::Path::new(path);
    p.with_extension(ext).display().to_string()
}

pub fn dirs_temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = std::fs::create_dir_all(&dir);
    dir
}
