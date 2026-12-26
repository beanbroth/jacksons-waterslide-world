use super::{Foam, Mat, MeshData};
use crate::core::Rgb;
use bytemuck::{Pod, Zeroable};
use glam::{Affine3A, Vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MeshId(pub u16);

// Every model in the game, filled once at startup. An id is an index into it
#[derive(Default)]
pub struct Meshes(pub Vec<MeshData>);

impl Meshes {
    pub fn add(&mut self, mesh: MeshData) -> MeshId {
        self.0.push(mesh);
        MeshId((self.0.len() - 1) as u16)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Instance {
    // Rows of the 3x4 transform
    pub rows: [[f32; 4]; 3],
    pub tint_a: [u8; 4],
    pub tint_b: [u8; 4],
}

// What to draw this frame. Cleared and refilled each frame, one bucket a mesh, so nothing allocates once warm
#[derive(Default)]
pub struct Queue {
    pub buckets: Vec<Vec<Instance>>,
    pub sprites: Vec<Sprite>,
    pub foam: Foam,
    // The giant trampoline's, if one is near
    pub mat: Option<Mat>,
    // On the title stage, with no slide, land, sea or clouds to draw
    pub staged: bool,
}

impl Queue {
    pub fn new(meshes: usize) -> Self {
        Self { buckets: vec![Vec::new(); meshes], ..Self::default() }
    }

    pub fn clear(&mut self) {
        self.buckets.iter_mut().for_each(Vec::clear);
        self.sprites.clear();
        self.foam.clear();
        self.mat = None;
        self.staged = false;
    }

    pub fn push(&mut self, mesh: MeshId, at: Affine3A, a: Rgb, b: Rgb) {
        let (m, t) = (at.matrix3, at.translation);
        let row = |i: usize| [m.x_axis[i], m.y_axis[i], m.z_axis[i], t[i]];
        if let Some(bucket) = self.buckets.get_mut(mesh.0 as usize) {
            bucket.push(Instance { rows: [row(0), row(1), row(2)], tint_a: a.0, tint_b: b.0 });
        }
    }
}

// Mirrored by the `shape` branches in shaders/sprite.frag
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpriteShape {
    Drop,
    Foam,
    Ring,
    Star,
    Glow,
    Confetti,
    Streak,
    Heart,
    Bubble,
    Flake,
    Glint,
    Flame,
}

// A camera-facing quad. `axis` stretches it along a world direction, zero for a plain billboard. A flat one lies on the
// surface whose normal is `axis` instead
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Sprite {
    pub pos: [f32; 3],
    pub size: f32,
    pub axis: [f32; 3],
    pub spin: f32,
    pub color: [u8; 4],
    pub shape: [u8; 4],
}

impl Sprite {
    pub fn new(shape: SpriteShape, pos: Vec3, size: f32, axis: Vec3, spin: f32, color: Rgb) -> Self {
        Self { pos: pos.to_array(), size, axis: axis.to_array(), spin, color: color.0, shape: [shape as u8, 0, 0, 0] }
    }

    pub fn flat(shape: SpriteShape, pos: Vec3, size: f32, normal: Vec3, spin: f32, color: Rgb) -> Self {
        Self { shape: [shape as u8, 1, 0, 0], ..Self::new(shape, pos, size, normal, spin, color) }
    }
}
