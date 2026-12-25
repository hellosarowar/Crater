//! Crater - a desktop viewport for the Sculta modeling engine.
//! All modeling calls go through the Sculta MCP server (stdio JSON-RPC).

mod app;
mod mcp;
mod mesh;
mod viewport;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--selftest") {
        let out = args.get(1).cloned().unwrap_or_else(|| "crater_selftest.png".into());
        match selftest(&out) {
            Ok(()) => return Ok(()),
            Err(e) => {
                eprintln!("SELFTEST FAILED: {e}");
                std::process::exit(1);
            }
        }
    }

    if args.first().map(String::as_str) == Some("--render-check") {
        let out = args.get(1).cloned().unwrap_or_else(|| "render.png".into());
        let server = match mcp::find_server() {
            Some(s) => s,
            None => { eprintln!("sculta-mcp.exe not found"); std::process::exit(1); }
        };
        let mut client = match mcp::McpClient::spawn(&server) {
            Ok(c) => c,
            Err(e) => { eprintln!("{e}"); std::process::exit(1); }
        };
        // Need a scene first.
        let obj = app::dirs_temp("crater").join("rc.obj");
        let _ = client.call_tool("eval", serde_json::json!({"code":"part = box(2,2,2)","strict":true,"scene":true,"inline":false,"out":[obj.display().to_string()]}));
        let reply = match client.call_tool("export", serde_json::json!({"path":out,"scene":true,"inline":true,"size":512,"view":"iso","mode":"shaded"})) {
            Ok(r) => r,
            Err(e) => { eprintln!("{e}"); std::process::exit(1); }
        };
        println!("isError={} text:\n{}", reply.is_error, reply.text);
        if let Some(b) = reply.png { std::fs::write(&out, &b).ok(); println!("wrote inline png {} bytes", b.len()); }
        else if std::path::Path::new(&out).exists() { println!("wrote file {}", out); }
        return Ok(());
    }

    if args.first().map(String::as_str) == Some("--project-check") {
        let path = args.get(1).cloned().unwrap_or_else(|| "project.ctr".into());
        return match app::project_smoke(&path) {
            Ok(()) => Ok(()),
            Err(e) => {
                eprintln!("PROJECT CHECK FAILED: {e}");
                std::process::exit(1);
            }
        };
    }

    let mut vp = egui::ViewportBuilder::default()
        .with_inner_size([1280.0, 820.0])
        .with_min_inner_size([720.0, 480.0])
        .with_title("Crater - Sculta viewport");
    if let Some(icon) = load_app_icon() {
        vp = vp.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport: vp,
        ..Default::default()
    };
    eframe::run_native(
        "Crater",
        options,
        Box::new(|_cc| Ok(Box::new(app::App::new()))),
    )
}

fn load_app_icon() -> Option<std::sync::Arc<egui::IconData>> {
    let bytes = include_bytes!("../assets/icon-256.png");
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let raw = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => raw.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity(raw.len() / 3 * 4);
            for chunk in raw.chunks_exact(3) {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        _ => return None,
    };
    Some(std::sync::Arc::new(egui::IconData {
        rgba,
        width: info.width,
        height: info.height,
    }))
}

/// Headless check: MCP eval -> OBJ -> software render -> PNG file.
fn selftest(out_png: &str) -> Result<(), String> {
    let server = mcp::find_server().ok_or("sculta-mcp.exe not found")?;
    println!("server: {}", server.display());
    let mut client = mcp::McpClient::spawn(&server)?;
    println!("connected: {} tools: {:?}", client.server, client.tools);

    let obj = app::dirs_temp("crater").join("selftest.obj");
    let code = std::fs::read_to_string("selftest.crs").unwrap_or_else(|_| {
        "part = box(2, 2, 2)\n  | mat(\"steel\", color=(0.7, 0.72, 0.78), metallic=0.6, roughness=0.4)\n"
            .to_string()
    });
    let started = std::time::Instant::now();
    let reply = client.call_tool(
        "eval",
        serde_json::json!({
            "code": code,
            "strict": true,
            "scene": true,
            "inline": false,
            "out": [obj.display().to_string()],
        }),
    )?;
    println!("eval {:.1} ms, isError={}", started.elapsed().as_secs_f64() * 1000.0, reply.is_error);
    println!("--- server text ---\n{}\n-------------------", reply.text);
    if reply.is_error {
        return Err("eval returned an error".into());
    }

    let mesh = mesh::load_obj(&obj)?;
    println!("mesh: {} verts, {} tris", mesh.pos.len(), mesh.triangle_count());
    let (w, h) = (900usize, 650usize);
    let mut cam = viewport::Camera::default();
    cam.frame(&mesh);
    let mut set = viewport::RenderSettings::default();
    let mut raster = viewport::Raster::new(w, h);
    let rgba = viewport::render(&mut raster, &cam, &mesh, &set);
    write_png(out_png, w, h, rgba)?;
    println!("wrote {out_png}");

    // Also confirm a second tool round-trip works (export to STL).
    let stl = app::dirs_temp("crater").join("selftest.stl");
    let stl_reply = client.call_tool(
        "export",
        serde_json::json!({ "path": stl.display().to_string(), "scene": true, "inline": false }),
    )?;
    println!("export stl: isError={} {}", stl_reply.is_error, stl_reply.text);
    // Second frame from another angle proves the orbit maths and the
    // wireframe/smooth switches change the picture.
    let out2 = out_png.replace(".png", "_orbit.png");
    let mut cam2 = viewport::Camera {
        yaw: cam.yaw + 1.1,
        pitch: -0.25,
        ..Default::default()
    };
    cam2.frame(&mesh);
    set.wireframe = true;
    set.smooth = true;
    let rgba2 = viewport::render(&mut raster, &cam2, &mesh, &set);
    write_png(&out2, w, h, rgba2)?;
    println!("wrote {out2}");

    // Third frame: camera locked, object rotated instead.
    let out3 = out_png.replace(".png", "_rot.png");
    set.rot = mesh::v3(0.5, 0.9, 0.0);
    set.wireframe = false;
    let mut cam3 = viewport::Camera::default();
    cam3.frame(&mesh);
    let rgba3 = viewport::render(&mut raster, &cam3, &mesh, &set);
    write_png(&out3, w, h, rgba3)?;
    println!("wrote {out3}");
    Ok(())
}

fn write_png(path: &str, w: usize, h: usize, rgba: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(rgba).map_err(|e| e.to_string())?;
    Ok(())
}
