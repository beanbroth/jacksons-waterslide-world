use super::kit::Kit;
use glam::{Affine3A, Vec3};

// The smallest thing that still reads as round
pub fn bead(b: &mut Kit, at: Affine3A, center: [f32; 3], radius: f32) {
    b.at(at * Affine3A::from_translation(center.into()));
    let ring = [Vec3::X, Vec3::NEG_Z, Vec3::NEG_X, Vec3::Z].map(|v| v * radius);
    for i in 0..4 {
        b.flat_polygon(&[ring[i], ring[(i + 1) % 4], Vec3::Y * radius]);
        b.flat_polygon(&[ring[(i + 1) % 4], ring[i], Vec3::NEG_Y * radius]);
    }
}

