mod bake;
mod cull;
#[cfg(test)]
pub mod fights;
mod foam;
mod gl;
mod hills;
mod land;
mod library;
mod mat;
pub mod mesh;
mod picture;
pub mod queue;
mod renderer;
mod scene;
mod shadow;
mod simplify;
mod slide;
mod sprites;
mod stuff;
mod thin;
mod toys;

pub use cull::Ball;
pub use hills::{HillMesh, HillVertex};
pub use foam::{Foam, FoamKind, FoamVertex};
pub use library::{Library, Model};
pub use mat::{DENTS, Mat, RINGS};
pub use mesh::{Builder, MeshData, Paint, Slot};
pub use queue::{Instance, MeshId, Meshes, Queue, Sprite, SpriteShape};
pub use renderer::Renderer;
pub use stuff::Stuff;
pub use thin::{Stretch, thin};

use crate::core::Rgb;
use bytemuck::{Pod, Zeroable};
use crate::core::ramp;
use glam::{Affine3A, Mat4, Vec2, Vec3};

#[derive(Clone, Copy)]
pub struct View {
    pub eye: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    // Vertical, radians
    pub fov: f32,
    // The shadow map is centred here
    pub focus: Vec3,
    pub time: f32,
}

// Things whose skin is nearer the eye than this many metres dwindle, and are gone at the first
const GONE: f32 = 2.0;
const WHOLE: f32 = 4.5;
// Metres to the nearest and furthest thing drawn. The nearer the first, the coarser depths are far away, and walls flicker
const NEAR: f32 = 0.5;
const FAR: f32 = 900.0;

impl View {
    // Shrinks a thing about its middle before it can fill the screen. `off` is metres from the eye to its skin
    pub fn shy(&self, middle: Vec3, off: f32) -> Option<Affine3A> {
        let share = ramp(GONE, WHOLE, off);
        let shrunk = || Affine3A::from_translation(middle) * Affine3A::from_scale(Vec3::splat(share)) * Affine3A::from_translation(-middle);
        (share > 0.0).then(|| if share < 1.0 { shrunk() } else { Affine3A::IDENTITY })
    }

    pub fn matrix(&self, aspect: f32) -> Mat4 {
        Mat4::perspective_rh_gl(self.fov, aspect, NEAR, FAR) * Mat4::look_at_rh(self.eye, self.target, self.up)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct SlideVertex {
    pub pos: [f32; 3],
    // Metres across from the centre and along from the lane's start
    pub flow: [f32; 2],
    pub normal: [i8; 4],
    // The water packs its state in here instead, see course/water.rs
    pub color: [u8; 4],
    // Down the slide, along the surface. `SlideChunk::new` works it out
    pub along: [i8; 4],
}

impl SlideVertex {
    pub fn new(pos: Vec3, normal: Vec3, x: f32, s: f32, color: Rgb) -> Self {
        Self { pos: pos.to_array(), flow: [x, s], normal: mesh::pack(normal), color: color.0, along: [0; 4] }
    }
}

pub struct SlideChunk {
    pub verts: Vec<SlideVertex>,
    pub indices: Vec<u16>,
    // Fewer triangles over the same corners, for when it is far away
    pub far: Vec<u16>,
    pub center: Vec3,
    pub reach: f32,
}

impl SlideChunk {
    pub fn new(mut verts: Vec<SlideVertex>, indices: Vec<u16>, far: Vec<u16>) -> Self {
        assert!(verts.len() < 65_536, "slide chunk has too many vertices for 16-bit indices");
        let center = verts.iter().map(|v| Vec3::from(v.pos)).sum::<Vec3>() / verts.len().max(1) as f32;
        let reach = verts.iter().map(|v| Vec3::from(v.pos).distance(center)).fold(0.0, f32::max);
        downhill(&mut verts, &indices);
        Self { verts, indices, far, center, reach }
    }
}

// The direction flow's second axis grows in at every vertex, which the water shader ripples and streaks along
fn downhill(verts: &mut [SlideVertex], indices: &[u16]) {
    let mut sums = vec![Vec3::ZERO; verts.len()];
    for t in indices.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| &verts[i as usize]);
        let (ab, ac) = (Vec3::from(b.pos) - Vec3::from(a.pos), Vec3::from(c.pos) - Vec3::from(a.pos));
        let (fb, fc) = (Vec2::from(b.flow) - Vec2::from(a.flow), Vec2::from(c.flow) - Vec2::from(a.flow));
        let along = (ac * fb.x - ab * fc.x) * fb.perp_dot(fc).signum();
        for i in t {
            sums[*i as usize] += along;
        }
    }
    for (v, sum) in verts.iter_mut().zip(sums) {
        v.along = mesh::pack(sum.normalize_or(Vec3::NEG_Z));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_runs_the_way_the_flow_grows() {
        let point = |x: f32, s: f32| SlideVertex::new(Vec3::new(-s, 0.0, -x), Vec3::Y, x, s, Rgb::hex(0));
        for indices in [vec![0, 1, 2, 2, 1, 3], vec![0, 2, 1, 2, 3, 1]] {
            let chunk = SlideChunk::new(vec![point(0.0, 0.0), point(1.0, 0.0), point(0.0, 1.0), point(1.0, 1.0)], indices, Vec::new());
            assert!(chunk.verts.iter().all(|v| v.along == [-127, 0, 0, 0]));
        }
    }
}
