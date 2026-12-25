//! Camera, orbit controls and a small software rasterizer (z-buffer, one
//! directional light). No GPU or graphics driver needed: the result is an RGBA
//! image that egui uploads as a texture.

use crate::mesh::{v3, Mesh, Vec3};

#[derive(Clone, Copy, PartialEq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub target: Vec3,
    pub fov_deg: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            yaw: 0.7,
            pitch: 0.45,
            dist: 8.0,
            target: v3(0.0, 0.0, 0.0),
            fov_deg: 45.0,
        }
    }
}

impl Camera {
    pub fn frame(&mut self, mesh: &Mesh) {
        self.target = mesh.center();
        let r = mesh.radius().max(0.5);
        self.dist = r * 3.0;
    }

    pub fn eye(&self) -> Vec3 {
        let cp = self.pitch.cos();
        let dir = v3(cp * self.yaw.sin(), self.pitch.sin(), cp * self.yaw.cos());
        self.target.add(dir.scale(self.dist))
    }

    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.yaw -= dx * 0.01;
        self.pitch = (self.pitch + dy * 0.01).clamp(-1.5, 1.5);
    }

    pub fn zoom(&mut self, scroll: f32, radius: f32) {
        let f = (1.0 - scroll * 0.0015).clamp(0.5, 2.0);
        self.dist = (self.dist * f).clamp(radius * 0.15, radius * 40.0);
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        let eye = self.eye();
        let fwd = self.target.sub(eye).norm();
        let right = fwd.cross(v3(0.0, 1.0, 0.0)).norm();
        let up = right.cross(fwd).norm();
        let s = self.dist * 0.0015;
        self.target = self
            .target
            .add(right.scale(-dx * s))
            .add(up.scale(dy * s));
    }
}

pub struct Frame {
    /// Screen-space point. `invw` is 1/view depth (bigger = closer).
    pub x: f32,
    pub y: f32,
    pub invw: f32,
}

pub struct Scene {
    pub eye: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub fwd: Vec3,
    pub tan_half: f32,
    pub aspect: f32,
    pub w: usize,
    pub h: usize,
}

impl Scene {
    pub fn project(&self, p: Vec3) -> Option<Frame> {
        let d = p.sub(self.eye);
        let z = d.dot(self.fwd);
        if z <= 1e-3 {
            return None;
        }
        let x = d.dot(self.right);
        let y = d.dot(self.up);
        let nx = x / (z * self.tan_half * self.aspect);
        let ny = y / (z * self.tan_half);
        Some(Frame {
            x: (nx * 0.5 + 0.5) * self.w as f32,
            y: (0.5 - ny * 0.5) * self.h as f32,
            invw: 1.0 / z,
        })
    }
}

pub struct Raster {
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
    depth: Vec<f32>,
}

impl Raster {
    pub fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            rgba: vec![0; w * h * 4],
            depth: vec![0.0; w * h],
        }
    }

    pub fn resize(&mut self, w: usize, h: usize) {
        if self.w != w || self.h != h {
            self.w = w;
            self.h = h;
            self.rgba = vec![0; w * h * 4];
            self.depth = vec![0.0; w * h];
        }
    }

    fn clear(&mut self, top: Rgb, bottom: Rgb) {
        for y in 0..self.h {
            let t = y as f32 / (self.h.max(2) - 1) as f32;
            let c = [
                (top.r as f32 + (bottom.r as f32 - top.r as f32) * t) as u8,
                (top.g as f32 + (bottom.g as f32 - top.g as f32) * t) as u8,
                (top.b as f32 + (bottom.b as f32 - top.b as f32) * t) as u8,
            ];
            for x in 0..self.w {
                let i = (y * self.w + x) * 4;
                self.rgba[i] = c[0];
                self.rgba[i + 1] = c[1];
                self.rgba[i + 2] = c[2];
                self.rgba[i + 3] = 255;
            }
        }
        self.depth.fill(0.0);
    }

    fn plot(&mut self, x: i32, y: i32, c: Rgb, invw: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let i = y as usize * self.w + x as usize;
        if invw < self.depth[i] {
            return;
        }
        self.depth[i] = invw;
        let o = i * 4;
        self.rgba[o] = c.r;
        self.rgba[o + 1] = c.g;
        self.rgba[o + 2] = c.b;
    }

    /// `bias` shifts the depth slightly: < 1 sinks a line behind coplanar
    /// faces (grid), > 1 lifts it in front of them (mesh edges).
    fn line(&mut self, a: &Frame, b: &Frame, c: Rgb, bias: f32) {
        let steps = ((a.x - b.x).abs().max((a.y - b.y).abs()) as i32).max(1);
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let x = a.x + (b.x - a.x) * t;
            let y = a.y + (b.y - a.y) * t;
            let invw = (a.invw + (b.invw - a.invw) * t) * bias;
            self.plot(x as i32, y as i32, c, invw);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn triangle(
        &mut self,
        a: &Frame,
        b: &Frame,
        c: &Frame,
        na: Vec3,
        nb: Vec3,
        nc: Vec3,
        base: Rgb,
        light: Vec3,
        wire: Option<Rgb>,
    ) {
        let minx = a.x.min(b.x).min(c.x).floor().max(0.0) as i32;
        let maxx = a.x.max(b.x).max(c.x).ceil().min(self.w as f32 - 1.0) as i32;
        let miny = a.y.min(b.y).min(c.y).floor().max(0.0) as i32;
        let maxy = a.y.max(b.y).max(c.y).ceil().min(self.h as f32 - 1.0) as i32;
        if minx > maxx || miny > maxy {
            return;
        }
        let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        if area.abs() < 1e-6 {
            return;
        }
        let inv_area = 1.0 / area;
        for py in miny..=maxy {
            for px in minx..=maxx {
                let cx = px as f32 + 0.5;
                let cy = py as f32 + 0.5;
                let w0 = ((b.x - cx) * (c.y - cy) - (c.x - cx) * (b.y - cy)) * inv_area;
                let w1 = ((c.x - cx) * (a.y - cy) - (a.x - cx) * (c.y - cy)) * inv_area;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let invw = a.invw * w0 + b.invw * w1 + c.invw * w2;
                let i = py as usize * self.w + px as usize;
                if invw < self.depth[i] {
                    continue;
                }
                self.depth[i] = invw;
                let n = na
                    .scale(w0)
                    .add(nb.scale(w1))
                    .add(nc.scale(w2))
                    .norm();
                let mut ndl = n.dot(light).abs();
                // Ambient plus a soft fresnel-ish fill so silhouettes read well.
                ndl = 0.28 + 0.72 * ndl;
                let spec = n.dot(light).abs().powf(24.0) * 0.25;
                let o = i * 4;
                self.rgba[o] = (base.r as f32 * ndl + 255.0 * spec).min(255.0) as u8;
                self.rgba[o + 1] = (base.g as f32 * ndl + 255.0 * spec).min(255.0) as u8;
                self.rgba[o + 2] = (base.b as f32 * ndl + 255.0 * spec).min(255.0) as u8;
            }
        }
        if let Some(wc) = wire {
            self.line(a, b, wc, 1.01);
            self.line(b, c, wc, 1.01);
            self.line(c, a, wc, 1.01);
        }
    }
}

pub struct RenderSettings {
    pub bg_top: Rgb,
    pub bg_bottom: Rgb,
    pub model: Rgb,
    pub wireframe: bool,
    pub smooth: bool,
    pub grid: bool,
    /// Object rotation in radians (Euler: X, then Y, then Z), around the model centre.
    pub rot: Vec3,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            bg_top: Rgb::new(48, 52, 62),
            bg_bottom: Rgb::new(20, 22, 28),
            model: Rgb::new(196, 200, 210),
            wireframe: false,
            smooth: false,
            grid: true,
            rot: v3(0.0, 0.0, 0.0),
        }
    }
}

fn rot_x(p: Vec3, a: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    v3(p.x, p.y * c - p.z * s, p.y * s + p.z * c)
}

fn rot_y(p: Vec3, angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    v3(p.x * c + p.z * s, p.y, -p.x * s + p.z * c)
}

fn rot_z(p: Vec3, a: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    v3(p.x * c - p.y * s, p.x * s + p.y * c, p.z)
}

/// Euler rotation X -> Y -> Z.
pub fn apply_rot(p: Vec3, r: Vec3) -> Vec3 {
    rot_z(rot_y(rot_x(p, r.x), r.y), r.z)
}

pub fn render<'a>(
    raster: &'a mut Raster,
    cam: &Camera,
    mesh: &Mesh,
    set: &RenderSettings,
) -> &'a [u8] {
    raster.clear(set.bg_top, set.bg_bottom);

    let eye = cam.eye();
    let fwd = cam.target.sub(eye).norm();
    let right = fwd.cross(v3(0.0, 1.0, 0.0)).norm();
    let up = right.cross(fwd).norm();
    let scene = Scene {
        eye,
        right,
        up,
        fwd,
        tan_half: (cam.fov_deg.to_radians() * 0.5).tan(),
        aspect: raster.w as f32 / raster.h.max(1) as f32,
        w: raster.w,
        h: raster.h,
    };

    // Model transform: rotate the object around its own centre.
    let center = mesh.center();
    let rot = set.rot;

    if set.grid {
        draw_grid(raster, &scene, mesh);
    }

    let light = v3(-0.45, 0.75, 0.5).norm();
    let wire = if set.wireframe {
        Some(Rgb::new(30, 34, 42))
    } else {
        None
    };

    for (i, t) in mesh.tris.iter().enumerate() {
        let p0 = center.add(apply_rot(mesh.pos[t[0] as usize].sub(center), rot));
        let p1 = center.add(apply_rot(mesh.pos[t[1] as usize].sub(center), rot));
        let p2 = center.add(apply_rot(mesh.pos[t[2] as usize].sub(center), rot));
        let (Some(a), Some(b), Some(c)) = (
            scene.project(p0),
            scene.project(p1),
            scene.project(p2),
        ) else {
            continue;
        };
        let n = apply_rot(mesh.tri_normal[i], rot);
        let (na, nb, nc) = if set.smooth {
            (
                apply_rot(mesh.vert_normal[t[0] as usize], rot),
                apply_rot(mesh.vert_normal[t[1] as usize], rot),
                apply_rot(mesh.vert_normal[t[2] as usize], rot),
            )
        } else {
            (n, n, n)
        };
        raster.triangle(&a, &b, &c, na, nb, nc, set.model, light, wire);
    }

    &raster.rgba
}

fn draw_grid(raster: &mut Raster, scene: &Scene, mesh: &Mesh) {
    // Static world grid on the model's floor; it does not turn with the object.
    let y = mesh.min.y;
    let span = (mesh.radius() * 4.0).max(2.0);
    let step = (span / 10.0).max(0.25);
    let steps = 10;
    let minor = Rgb::new(64, 68, 78);
    let major = Rgb::new(92, 98, 112);
    for i in -steps..=steps {
        let f = i as f32 * step;
        let c = if i % 5 == 0 { major } else { minor };
        let segs = [
            (v3(-span, y, f), v3(span, y, f)),
            (v3(f, y, -span), v3(f, y, span)),
        ];
        for (p0, p1) in segs {
            if let (Some(a), Some(b)) = (scene.project(p0), scene.project(p1)) {
                raster.line(&a, &b, c, 0.99);
            }
        }
    }
    // Axis lines.
    let axis_x = Rgb::new(150, 80, 80);
    let axis_z = Rgb::new(80, 110, 150);
    if let (Some(a), Some(b)) = (
        scene.project(v3(0.0, y + 1e-3, 0.0)),
        scene.project(v3(span, y + 1e-3, 0.0)),
    ) {
        raster.line(&a, &b, axis_x, 0.99);
    }
    if let (Some(a), Some(b)) = (
        scene.project(v3(0.0, y + 1e-3, 0.0)),
        scene.project(v3(0.0, y + 1e-3, span)),
    ) {
        raster.line(&a, &b, axis_z, 0.99);
    }
}
