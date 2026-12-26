use super::kit::{Kit, rod};
use super::look::shiny;
use crate::render::Paint;
use glam::{Affine3A, Vec3};

const WHITE: Paint = shiny(0xffffff);

// Little flags on a sagging line, from one end to the other
pub fn flag_line(b: &mut Kit, at: Affine3A, from: Vec3, to: Vec3, sag: f32, flags: usize, paints: &[Paint]) {
    let hang = |t: f32| from.lerp(to, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t);
    b.paint(WHITE);
    let thick = (to - from).length() * 0.002 + 0.01;
    for i in 0..8 {
        rod(b, at, hang(i as f32 / 8.0).into(), hang((i + 1) as f32 / 8.0).into(), (thick, thick), 3);
    }
    let along = (to - from).normalize();
    for i in 0..flags {
        let middle = hang((i as f32 + 0.5) / flags as f32);
        let half = along * (to - from).length() / flags as f32 * 0.36;
        let paint = paints[i % paints.len()];
        b.paint(paint.glow(paint.glow.max(0.25)));
        super::kit::sheet(b, at, &[middle + half, middle - half, middle - Vec3::Y * half.length() * 2.3]);
    }
}
