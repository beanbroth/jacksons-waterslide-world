use crate::render::MeshData;
use crate::render::mesh::Vertex;
use glam::Vec3;

fn between(a: &Vertex, b: &Vertex, t: f32) -> Vertex {
    let mix = |i: usize| (a.normal[i] as f32 + (b.normal[i] as f32 - a.normal[i] as f32) * t).round() as i8;
    Vertex { pos: Vec3::from(a.pos).lerp(Vec3::from(b.pos), t).to_array(), normal: [mix(0), mix(1), mix(2), 0], ..*a }
}

// What is left of a model over a height. The cut end is open
pub fn above(mesh: &MeshData, height: f32) -> MeshData {
    let mut left = MeshData::default();
    for t in mesh.indices.chunks_exact(3) {
        let corners = [t[0], t[1], t[2]].map(|i| mesh.verts[i as usize]);
        let first = left.verts.len() as u16;
        for i in 0..3 {
            let (a, b) = (&corners[i], &corners[(i + 1) % 3]);
            let (over, next) = (a.pos[1] - height, b.pos[1] - height);
            if over >= 0.0 {
                left.verts.push(*a);
            }
            if (over < 0.0) != (next < 0.0) {
                left.verts.push(between(a, b, over / (over - next)));
            }
        }
        for i in first + 2..left.verts.len() as u16 {
            left.indices.extend([first, i - 1, i]);
        }
    }
    left
}
