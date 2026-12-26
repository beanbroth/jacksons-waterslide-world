use super::kit::{Kit, rock};
use super::look::Look;
use crate::core::Rgb;
use crate::render::Paint;
use glam::{Affine3A, Vec3};
use std::f32::consts::PI;

// A bar of land bent round the pool, open towards +z. Its ends taper into the water
pub fn crescent(b: &mut Kit, look: &Look) {
    let at = Affine3A::IDENTITY;
    let bar = |b: &mut Kit, paint: Paint, middle: f32, half: f32, low: f32, high: f32, edge: f32, span: f32, cols: usize| {
        let point = |u: f32, v: f32| {
            let turn = (u - 0.5) * 2.0 * span;
            let taper = (1.0 - ((u - 0.5) * 2.0).powi(4)).max(0.0).sqrt();
            let (up, out) = (v.clamp(0.0, 1.0) * PI).sin_cos();
            let wide = half * (0.15 + 0.85 * taper) * (1.0 + 0.1 * (turn * 7.0).sin());
            let r = middle - out.signum() * out.abs().powf(edge) * wide;
            Vec3::new(turn.sin() * r, low + high * taper * up.max(0.0).powf(edge), -turn.cos() * r)
        };
        let (cols, rows) = if b.far { (cols * 5 / 8, 4) } else { (cols, 6) };
        b.at(at).paint(paint).surface(cols, rows, |u, v| {
            const E: f32 = 0.01;
            let (u0, v0) = (u.clamp(E, 1.0 - E), v.clamp(E, 1.0 - E));
            let n = (point(u0 + E, v0) - point(u0 - E, v0)).cross(point(u0, v0 + E) - point(u0, v0 - E));
            (point(u, v), n.normalize_or(Vec3::Y))
        });
    };
    bar(b, Paint::B.gloss(0.6).glow(0.15), 50.0, 21.0, -0.3, 0.7, 1.0, 1.95, 32);
    bar(b, look.sand, 50.0, 15.0, -0.2, 2.8, 1.3, 1.85, 32);
    bar(b, look.turf, 53.0, 8.5, 1.4, 2.6, 0.5, 1.6, 28);
    let around = |turn: f32, r: f32, y: f32, scale: f32| {
        let (x, z) = turn.sin_cos();
        at * Affine3A::from_translation(Vec3::new(x * r, y, -z * r)) * Affine3A::from_scale(Vec3::splat(scale)) * Affine3A::from_rotation_y(-turn)
    };
    b.paint(look.rock.shade(Rgb::hex(0xffffff).mix(look.rock.color, 0.8)));
    for (turn, r, size) in [(-1.66, 45.0, 3.0), (1.62, 46.0, 3.4), (-0.95, 63.0, 3.6), (0.2, 64.0, 3.0)] {
        rock(b, around(turn, r, 0.0, 1.0), [size, size * 0.8, size], 6, 2, r as u32);
    }
}
