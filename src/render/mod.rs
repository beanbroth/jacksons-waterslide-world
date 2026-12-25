pub mod gl;
pub mod mesh;
pub mod queue;
mod renderer;

pub use mesh::{Builder, MeshData, Paint, Slot};
pub use queue::{Instance, MeshId, Meshes, Queue, Sprite, SpriteShape};
pub use renderer::Renderer;

use crate::core::Rgb;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};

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

impl View {
    pub fn matrix(&self, aspect: f32) -> Mat4 {
        Mat4::perspective_rh_gl(self.fov, aspect, 0.2, 900.0) * Mat4::look_at_rh(self.eye, self.target, self.up)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct SlideVertex {
    pub pos: [f32; 3],
    // Metres across from the centre and along from the lane's start
    pub flow: [f32; 2],
    pub normal: [i8; 4],
    // Alpha is how wet the surface is
    pub color: [u8; 4],
}

impl SlideVertex {
    pub fn new(pos: Vec3, normal: Vec3, x: f32, s: f32, color: Rgb, wet: u8) -> Self {
        Self { pos: pos.to_array(), flow: [x, s], normal: mesh::pack(normal), color: color.alpha(wet).0 }
    }
}

pub struct SlideChunk {
    pub verts: Vec<SlideVertex>,
    pub indices: Vec<u16>,
    pub center: Vec3,
    pub reach: f32,
}

impl SlideChunk {
    pub fn new(verts: Vec<SlideVertex>, indices: Vec<u16>) -> Self {
        assert!(verts.len() < 65_536, "slide chunk has too many vertices for 16-bit indices");
        let center = verts.iter().map(|v| Vec3::from(v.pos)).sum::<Vec3>() / verts.len().max(1) as f32;
        let reach = verts.iter().map(|v| Vec3::from(v.pos).distance(center)).fold(0.0, f32::max);
        Self { verts, indices, center, reach }
    }
}
