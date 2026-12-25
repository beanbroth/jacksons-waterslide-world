use super::Frame;
use super::sheet::Point;
use crate::core::color::SLIDE_RED;
use crate::core::{Rgb, mix, ramp};
use glam::Vec3;
use std::f32::consts::PI;

pub const THICK: f32 = 0.2;
pub const TRIM: Rgb = Rgb::hex(0xfff4ec);
const BEAD: f32 = 0.17;
// The lip along a divider, which forks into the lips of the two walls it splits into
const SHARED_BEAD: f32 = 0.27;
const SHARED_LIFT: f32 = -0.03;
const BEAD_STEPS: usize = 5;
const WALL_STEPS: usize = 5;
const FLOOR_STEPS: usize = 2;
const OUTER_STEPS: usize = 3;
// Height up the wall where the water starts to thin out
const WATERLINE: f32 = 0.9;

fn steepest() -> f32 {
    let f = Frame { pos: Vec3::ZERO, tangent: Vec3::NEG_Z, up: Vec3::Y, right: Vec3::X, flat: 0.0, radius: 1.0, lanes: 1, ridge: 0.0 };
    f.half_width().asin()
}

// Metres from a trough's centre of the points across it, left to right
fn across(flat: f32, radius: f32, wall: usize, floor: usize) -> impl Iterator<Item = f32> {
    let side = move |i: usize| flat + radius * (steepest() * i as f32 / wall as f32).sin();
    let left = (1..=wall).rev().map(move |i| -side(i));
    let middle = (0..=floor).map(move |i| flat * (i as f32 / floor as f32 * 2.0 - 1.0));
    left.chain(middle).chain((1..=wall).map(side))
}

fn wet(height: f32) -> u8 {
    (255.0 - 200.0 * ramp(WATERLINE, 2.2, height)) as u8
}

// Points over the inside of the slide, one trough after another
pub fn inside(f: &Frame, lift: f32, color: Rgb) -> Vec<Point> {
    let lanes = f.lanes.max(1) as usize;
    let wide = f.lane_width();
    let flat = if lanes == 1 { f.flat } else { wide * 0.5 - (f.half_width() - f.flat) };
    let mut points = Vec::new();
    for lane in 0..lanes {
        let middle = f.lane_center(lane);
        for x in across(flat, f.radius, WALL_STEPS, FLOOR_STEPS) {
            // Just inside its own trough, as the profile has a corner on the divider
            let at = middle + x.clamp(0.001 - wide * 0.5, wide * 0.5 - 0.001);
            let normal = f.normal(at);
            points.push(Point { pos: f.point(at) + normal * lift, normal, x: middle + x, color, wet: wet(f.profile(at).0), cut: false });
        }
        if let Some(last) = points.last_mut() {
            last.cut = true;
        }
    }
    points
}

// How much of its own thickness and lip the left and right wall have, 0 where a wall is shared with the next trough
pub type Rims = [f32; 2];
pub const WHOLE: Rims = [1.0, 1.0];

// Points under the slide from right to left, `depth` out from the inside
pub fn outside(f: &Frame, rims: Rims, depth: f32, color: Rgb) -> Vec<Point> {
    let shell = Frame { lanes: 1, ridge: 0.0, ..*f };
    let mut points: Vec<Point> = across(f.flat, f.radius, OUTER_STEPS, 1)
        .map(|x| {
            let normal = shell.normal(x);
            let up_wall = (x.abs() - f.flat).max(0.0) / (f.half_width() - f.flat);
            let depth = depth * mix(1.0, rims[(x > 0.0) as usize].max(0.1), up_wall);
            Point { pos: shell.point(x) - normal * depth, normal: -normal, x, color, wet: 0, cut: false }
        })
        .collect();
    points.reverse();
    points
}

fn bead(out: &mut Vec<Point>, middle: Vec3, from: Vec3, over: Vec3, radius: f32, x: f32) {
    for i in 0..=BEAD_STEPS {
        let (sin, cos) = (PI * (1.4 * i as f32 / BEAD_STEPS as f32 - 0.2)).sin_cos();
        let normal = from * cos + over * sin;
        out.push(Point { pos: middle + normal * radius, normal, x, color: TRIM, wet: 0, cut: i == BEAD_STEPS });
    }
}

// The whole way round: left rim, inside with its dividers, right rim, underside
pub fn section(f: &Frame, rims: Rims) -> Vec<Point> {
    let half = f.half_width();
    let rim = |x: f32, own: f32| {
        let (normal, up) = (f.normal(x), f.across(x) * x.signum());
        let shared = f.point(x) + f.up * SHARED_LIFT;
        (shared.lerp(f.point(x) - normal * THICK * 0.5 + up * 0.04, own), normal, up, mix(SHARED_BEAD, BEAD, own))
    };
    let mut points = Vec::with_capacity(64);
    let (middle, normal, up, size) = rim(-half, rims[0]);
    bead(&mut points, middle, -normal, up, size, -half);

    let inside = inside(f, 0.0, SLIDE_RED);
    let each = inside.len() / f.lanes.max(1) as usize;
    for (lane, trough) in inside.chunks(each).enumerate() {
        if lane > 0 {
            let x = trough[0].x;
            let size = SHARED_BEAD * ramp(0.0, 1.0, f.ridge);
            bead(&mut points, f.point(x - 0.001) + f.up * SHARED_LIFT * f.ridge, -f.right, f.up, size, x);
        }
        points.extend_from_slice(trough);
    }

    let (middle, normal, up, size) = rim(half, rims[1]);
    bead(&mut points, middle, normal, up, size, half);
    points.extend(outside(f, rims, THICK, SLIDE_RED.scale(0.8)));
    points
}
