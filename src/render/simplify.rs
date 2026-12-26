use super::cull::Ball;
use super::mesh::{MeshData, Vertex, pack};
use crate::core::QuickMap;
use glam::{IVec3, Vec3};

// Cells across a model that its corners snap together in, the finest that is worth it
const CELLS: [f32; 4] = [16.0, 12.0, 8.0, 6.0];
// A simpler model has at most this share of the triangles to be worth a second draw
const WORTH: f32 = 0.5;
const SMALL: usize = 240;
// Prints are small, so they keep this many times finer corners or an eye would vanish
const PRINT: f32 = 3.0;

// A rougher copy for far away and the size of its cells: corners that share a cell become one, and triangles that
// flattens go. None when the model is simple already
pub fn simplify(mesh: &MeshData, bounds: Ball) -> Option<(MeshData, f32)> {
    if mesh.indices.len() < SMALL {
        return None;
    }
    let most = (mesh.indices.len() as f32 * WORTH) as usize;
    let mut copies = CELLS.iter().map(|&cells| (snap(mesh, bounds, cells), bounds.reach * 2.0 / cells));
    copies.find(|(m, _)| (1..=most).contains(&m.indices.len()))
}

fn snap(mesh: &MeshData, bounds: Ball, cells: f32) -> MeshData {
    let cell = |v: &Vertex| {
        let cells = if v.look[2] > 0 { cells * PRINT } else { cells };
        ((Vec3::from(v.pos) - bounds.center) * (cells * 0.5 / bounds.reach)).round().as_ivec3()
    };
    // The outermost corner stands for its cell, so the outline keeps its size. Prints keep their own, or they would sink
    // into what they are on
    let cells: Vec<IVec3> = mesh.verts.iter().map(cell).collect();
    let mut corners: QuickMap<(IVec3, u8), Vec3> = QuickMap::default();
    for (v, &cell) in mesh.verts.iter().zip(&cells) {
        let pos = Vec3::from(v.pos);
        let corner = corners.entry((cell, v.look[2])).or_insert(pos);
        if pos.distance_squared(bounds.center) > corner.distance_squared(bounds.center) {
            *corner = pos;
        }
    }
    let mut simple = MeshData::default();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut made: QuickMap<(IVec3, [u8; 4], [u8; 4], usize), u16> = QuickMap::default();
    for t in mesh.indices.chunks_exact(3) {
        let corner = [t[0], t[1], t[2]].map(|i| i as usize);
        let (v, cells) = (corner.map(|i| mesh.verts[i]), corner.map(|i| cells[i]));
        if cells[0] == cells[1] || cells[1] == cells[2] || cells[2] == cells[0] {
            continue;
        }
        for (v, cell) in v.iter().zip(cells) {
            let normal = Vec3::new(v.normal[0] as f32, v.normal[1] as f32, v.normal[2] as f32);
            let side = normal.abs().max_position() * 2 + (normal[normal.abs().max_position()] > 0.0) as usize;
            let index = *made.entry((cell, v.color, v.look, side)).or_insert_with(|| {
                simple.verts.push(Vertex { pos: corners[&(cell, v.look[2])].to_array(), ..*v });
                normals.push(Vec3::ZERO);
                (simple.verts.len() - 1) as u16
            });
            normals[index as usize] += normal;
            simple.indices.push(index);
        }
    }
    for (v, normal) in simple.verts.iter_mut().zip(normals) {
        v.normal = pack(normal.normalize_or(Vec3::Y));
    }
    simple
}

#[cfg(test)]
mod tests {
    use super::super::Builder;
    use super::*;

    #[test]
    fn far_copy_is_smaller_and_keeps_its_size() {
        let mut b = Builder::new();
        b.ellipsoid(Vec3::new(2.0, 1.0, 1.0), 40);
        let mesh = b.done();
        let bounds = Ball::round(mesh.verts.iter().map(|v| Vec3::from(v.pos)));
        let (simple, _) = simplify(&mesh, bounds).expect("a fine ball simplifies");
        assert!(simple.indices.len() * 2 < mesh.indices.len());
        let after = Ball::round(simple.verts.iter().map(|v| Vec3::from(v.pos)));
        assert!((after.reach - bounds.reach).abs() < 0.1 * bounds.reach);

        let mut b = Builder::new();
        b.block(Vec3::ONE, 0.0, 0);
        let mesh = b.done();
        assert!(simplify(&mesh, Ball { center: Vec3::ZERO, reach: 0.9 }).is_none());
    }
}
