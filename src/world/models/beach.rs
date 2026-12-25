use super::kit::{Kit, gores, rod, slab, spot, turned};
use super::look::{Look, shiny};
use crate::render::Paint;
use glam::{Affine3A, Vec3};

const WHITE: Paint = shiny(0xffffff);

// A pyramid with the eaves hanging over
fn hip(b: &mut Kit, at: Affine3A, half: f32, low: f32, high: f32) {
    let c = [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].map(|(x, z)| Vec3::new(x * half, low, z * half));
    b.at(at);
    for i in 0..4 {
        b.flat_polygon(&[c[i], c[(i + 1) % 4], Vec3::Y * high]);
    }
    b.flat_polygon(&[c[3], c[2], c[1], c[0]]);
}

pub fn hut(b: &mut Kit, at: Affine3A, look: &Look, accent: Paint) {
    b.paint(look.wood);
    slab(b, at, [0.0, 0.3, 0.6], [5.4, 0.6, 6.2]);
    b.paint(look.wall);
    slab(b, at, [0.0, 2.0, 0.0], [4.2, 3.0, 4.0]);
    b.paint(accent);
    slab(b, at, [0.0, 1.55, 2.02], [1.3, 2.3, 0.12]);
    slab(b, at * turned(0.0, 3.0, 2.7, 0.0) * Affine3A::from_rotation_x(0.35), [0.0; 3], [4.0, 0.12, 1.6]);
    b.paint(look.window);
    slab(b, at, [2.06, 2.2, 0.0], [0.1, 1.2, 1.6]);
    slab(b, at, [-2.06, 2.2, 0.0], [0.1, 1.2, 1.6]);
    b.paint(look.roof);
    hip(b, at, 3.4, 3.3, 5.6);
    b.paint(look.roof.shade(look.roof.color.scale(0.92)));
    hip(b, at, 2.3, 4.8, 6.4);
}

pub fn umbrella(b: &mut Kit, at: Affine3A, stripe: Paint, gored: usize) {
    b.paint(WHITE);
    rod(b, at, [0.0; 3], [0.0, 3.1, 0.0], (0.09, 0.09), 6);
    gores(b, at, &[(2.1, 2.25), (1.35, 2.85), (0.0, 3.15)], &[stripe, WHITE], gored, 0.04);
    b.at(at).paint(stripe.shade(stripe.color.scale(0.85))).lathe(&[(0.0, 3.05), (2.1, 2.2)], gored);
}

pub fn lounger(b: &mut Kit, at: Affine3A, cushion: Paint) {
    if b.far {
        return;
    }
    b.paint(WHITE);
    slab(b, at, [0.0, 0.42, 0.35], [1.05, 0.14, 2.0]);
    slab(b, at, [0.0, 0.2, 1.1], [0.95, 0.4, 0.12]);
    slab(b, at, [0.0, 0.2, -0.5], [0.95, 0.4, 0.12]);
    b.paint(cushion);
    slab(b, at, [0.0, 0.55, 0.4], [0.9, 0.14, 1.9]);
    slab(b, at * spot(0.0, 0.95, -0.95) * Affine3A::from_rotation_x(-0.6), [0.0; 3], [0.9, 1.1, 0.16]);
}

pub fn lighthouse(b: &mut Kit, at: Affine3A, look: &Look, stripe: Paint) {
    let width = |y: f32| 2.5 - y * 0.075;
    for i in 0..5 {
        let (low, high) = (i as f32 * 3.0, (i + 1) as f32 * 3.0);
        b.at(at).paint(if i % 2 == 0 { look.accents[0].shade(WHITE.color).glow(0.0) } else { stripe });
        b.lathe(&[(width(low), low), (width(high), high)], 14);
    }
    b.paint(WHITE).lathe(&[(1.4, 15.0), (2.1, 15.3), (2.1, 15.7), (1.2, 15.7)], 14);
    b.paint(look.window.shade(crate::core::Rgb::hex(0xffe27a)).glow(0.8)).lathe(&[(1.05, 15.7), (1.05, 17.4)], 10);
    b.paint(stripe).lathe(&[(0.6, 17.2), (1.5, 17.4), (0.0, 19.0)], 12);
    for i in if b.far { 0..0 } else { 0..8 } {
        let (z, x) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        rod(b, at, [x * 1.95, 15.7, z * 1.95], [x * 1.95, 16.4, z * 1.95], (0.06, 0.06), 3);
    }
    b.paint(look.window);
    for (y, yaw) in [(4.0, 0.0), (8.2, 1.6), (11.8, 0.6), (5.0, 3.4)] {
        slab(b, at * turned(0.0, y, 0.0, yaw), [0.0, 0.0, width(y) - 0.04], [0.7, 1.1, 0.2]);
    }
    b.paint(stripe);
    slab(b, at, [0.0, 1.1, width(0.0) - 0.05], [1.3, 2.2, 0.2]);
}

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
