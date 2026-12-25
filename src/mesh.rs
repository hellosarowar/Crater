//! Triangle mesh plus a small Wavefront OBJ reader.
//! The viewport asks the Sculta MCP server for a `.obj` export and shows it.

#[derive(Clone, Copy, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3 { x, y, z }
}

impl Vec3 {
    pub fn sub(self, o: Vec3) -> Vec3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn add(self, o: Vec3) -> Vec3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn scale(self, s: f32) -> Vec3 {
        v3(self.x * s, self.y * s, self.z * s)
    }
    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: Vec3) -> Vec3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> Vec3 {
        let l = self.len();
        if l > 1e-9 {
            self.scale(1.0 / l)
        } else {
            v3(0.0, 0.0, 0.0)
        }
    }
}

#[derive(Default, Clone)]
pub struct Mesh {
    pub pos: Vec<Vec3>,
    /// Flat (per triangle) normals, index aligned with `tris`.
    pub tri_normal: Vec<Vec3>,
    /// Smooth (per vertex) normals, index aligned with `pos`.
    pub vert_normal: Vec<Vec3>,
    pub tris: Vec<[u32; 3]>,
    pub min: Vec3,
    pub max: Vec3,
}

impl Mesh {
    pub fn triangle_count(&self) -> usize {
        self.tris.len()
    }

    pub fn center(&self) -> Vec3 {
        v3(
            (self.min.x + self.max.x) * 0.5,
            (self.min.y + self.max.y) * 0.5,
            (self.min.z + self.max.z) * 0.5,
        )
    }

    pub fn radius(&self) -> f32 {
        self.max.sub(self.min).len() * 0.5
    }

    fn finish(&mut self) {
        if self.pos.is_empty() {
            self.min = v3(-1.0, -1.0, -1.0);
            self.max = v3(1.0, 1.0, 1.0);
            return;
        }
        let mut min = self.pos[0];
        let mut max = self.pos[0];
        for p in &self.pos {
            min.x = min.x.min(p.x);
            min.y = min.y.min(p.y);
            min.z = min.z.min(p.z);
            max.x = max.x.max(p.x);
            max.y = max.y.max(p.y);
            max.z = max.z.max(p.z);
        }
        self.min = min;
        self.max = max;

        self.tri_normal = Vec::with_capacity(self.tris.len());
        for t in &self.tris {
            let a = self.pos[t[0] as usize];
            let b = self.pos[t[1] as usize];
            let c = self.pos[t[2] as usize];
            self.tri_normal.push(b.sub(a).cross(c.sub(a)).norm());
        }

        let mut acc = vec![v3(0.0, 0.0, 0.0); self.pos.len()];
        for (i, t) in self.tris.iter().enumerate() {
            let n = self.tri_normal[i];
            for idx in t {
                acc[*idx as usize] = acc[*idx as usize].add(n);
            }
        }
        self.vert_normal = acc.into_iter().map(Vec3::norm).collect();
    }
}

fn parse_faces(
    text: &str,
    pos: &mut Vec<Vec3>,
    tris: &mut Vec<[u32; 3]>,
) -> Result<(), String> {
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.split_whitespace();
        match it.next() {
            Some("v") => {
                let n: Vec<f32> = it.filter_map(|s| s.parse::<f32>().ok()).collect();
                if n.len() >= 3 {
                    pos.push(v3(n[0], n[1], n[2]));
                }
            }
            Some("f") => {
                let mut idx: Vec<u32> = Vec::new();
                for tok in it {
                    let first = tok.split('/').next().unwrap_or("");
                    if let Ok(raw_i) = first.parse::<i64>() {
                        let n = pos.len() as i64;
                        let i = if raw_i < 0 { n + raw_i } else { raw_i - 1 };
                        if i >= 0 && i < n {
                            idx.push(i as u32);
                        }
                    }
                }
                if idx.len() >= 3 {
                    for k in 1..idx.len() - 1 {
                        tris.push([idx[0], idx[k], idx[k + 1]]);
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

pub fn load_obj(path: &std::path::Path) -> Result<Mesh, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut pos = Vec::new();
    let mut tris = Vec::new();
    parse_faces(&text, &mut pos, &mut tris)?;
    if pos.is_empty() {
        return Err("OBJ file has no vertices".to_string());
    }
    let mut mesh = Mesh {
        pos,
        tris,
        ..Default::default()
    };
    mesh.finish();
    Ok(mesh)
}

pub fn load_obj_str(text: &str) -> Result<Mesh, String> {
    let mut pos = Vec::new();
    let mut tris = Vec::new();
    parse_faces(text, &mut pos, &mut tris)?;
    let mut mesh = Mesh {
        pos,
        tris,
        ..Default::default()
    };
    mesh.finish();
    Ok(mesh)
}
