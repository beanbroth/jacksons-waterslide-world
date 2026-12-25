use super::SlideVertex;
use crate::core::color::STAR_GOLD;
use glam::Vec3;
use std::collections::HashMap;

// Metres between the cross sections a far piece keeps
const STEP: f32 = 6.0;
// Square metres. Bolts and joints are smaller
const SPECK: f32 = 0.02;

// Which cross sections far pieces keep: the first in every so many metres and the last. The water keeps the same ones
pub struct Stretch {
    pub start: f32,
    pub end: f32,
}

impl Stretch {
    pub fn section(&self, s: f32) -> i32 {
        if s >= self.end { i32::MAX } else { ((s - self.start) / STEP) as i32 }
    }
}

// Triangles for a piece far away, over the same corners. It leaves out cross sections but never the first and last, so
// a thin piece and a full one still meet
pub fn thin(verts: &[SlideVertex], indices: &[u16]) -> Vec<u16> {
    let start = verts.first().map_or(0.0, |v| v.flow[1]);
    let stretch = Stretch { start, end: verts.iter().map(|v| v.flow[1]).fold(start, f32::max) };
    let mut seen: HashMap<(u32, u32, [u8; 3]), u32> = HashMap::new();
    let mut kept: HashMap<(i32, i32, [u8; 3], u32), u16> = HashMap::new();
    let stand_ins: Vec<u16> = (0..).zip(verts).map(|(i, v)| {
        let [r, g, b, _] = v.color;
        let ([x, s], color) = (v.flow, [r, g, b]);
        // The rounded rims have several corners at the same place across
        let nth = seen.entry((x.to_bits(), s.to_bits(), color)).or_default();
        *nth += 1;
        // The arrows that warn of a jump are worth seeing from afar
        if color == STAR_GOLD.0[..3] {
            return i;
        }
        let section = stretch.section(s);
        *kept.entry((section, (x * 100.0).round() as i32, color, *nth)).or_insert(i)
    }).collect();
    let size = |t: &[u16; 3]| {
        let [a, b, c] = t.map(|i| Vec3::from(verts[i as usize].pos));
        (b - a).cross(c - a).length() * 0.5
    };
    let triangles = indices.chunks_exact(3).map(|t| [0, 1, 2].map(|i| stand_ins[t[i] as usize]));
    triangles.filter(|t| size(t) > SPECK).flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::{generate::generate, mesh};

    #[test]
    fn far_slide_is_light_and_still_whole() {
        for level in [1, 3, 14] {
            let chunks = mesh::build(&generate(level)).slide;
            let (mut full, mut few) = (0, 0);
            for chunk in &chunks {
                full += chunk.indices.len();
                few += chunk.far.len();
                let area = |indices: &[u16]| -> f32 {
                    let corner = |i: u16| Vec3::from(chunk.verts[i as usize].pos);
                    indices.chunks_exact(3).map(|t| (corner(t[1]) - corner(t[0])).cross(corner(t[2]) - corner(t[0])).length()).sum()
                };
                let left = area(&chunk.far) / area(&chunk.indices);
                assert!((0.85..1.1).contains(&left), "level {level}: {left} of the surface is left");
            }
            assert!(few * 2 < full);
        }
    }
}
