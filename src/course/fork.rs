use super::flight;
use super::pen::{Pen, RAMP, heading, lean, slice, soften};
use super::{Flavor, Frame};
use crate::core::{Rng, mix, ramp};
use glam::Vec3;

// Pitch of a trunk where it splits and joins
pub const PITCH: f32 = -0.12;
const SLOPE: f32 = -0.135;
// Half the flat floor of a branch where it leaves and meets the trunk
const FLAT: f32 = 0.9;
// Metres a branch takes to swing out to its own path, and back
const SWING: f32 = 58.0;
// Radius of the bend the whole fork follows
const SWEEP: f32 = 150.0;
const LANDING: f32 = -0.27;
const GAP: usize = 30;
const LANDING_FLAT: f32 = 3.0;

// The flat floor of a trunk whose `lanes` troughs are branches side by side
pub fn trunk_flat(lanes: usize) -> f32 {
    let one = Frame { flat: FLAT, ..slice(Vec3::ZERO, 0.0, 0.0, 0.0, 0.0) };
    lanes as f32 * one.half_width() - (one.half_width() - FLAT)
}

pub fn offset(lanes: usize, lane: usize) -> f32 {
    let trunk = Frame { flat: trunk_flat(lanes), lanes: lanes as u8, ..slice(Vec3::ZERO, 0.0, 0.0, 0.0, 0.0) };
    trunk.lane_center(lane)
}

pub struct Branch {
    pub flavor: Flavor,
    pub offset: f32,
    // Two when it has a jump in the middle
    pub runs: Vec<Run>,
}

pub struct Run {
    pub frames: Vec<Frame>,
    // Metres along the fork where it starts and ends, the same scale for every branch
    pub from: f32,
    pub to: f32,
}

// `y` is relative to the fork's start, a metre apart from `from`
struct Climb {
    from: usize,
    y: Vec<f32>,
}

// Its slope and curve are both level at the ends, so a branch leaves the trunk without a kink
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn out_and_back(u: f32, span: f32) -> f32 {
    ease(u / SWING) - ease((u - span + SWING) / SWING)
}

fn climb(from: usize, y: f32, mut slopes: Vec<f32>, lip: Option<f32>) -> Climb {
    soften(&mut slopes, 3, &mut Vec::new());
    if let Some(lip) = lip {
        let end = slopes.len() - 1;
        for (i, slope) in slopes.iter_mut().enumerate() {
            *slope = mix(slope.atan(), lip, ramp((end - RAMP) as f32, end as f32, i as f32)).tan();
        }
    }
    let mut heights = vec![y];
    for pair in slopes.windows(2) {
        heights.push(heights[heights.len() - 1] + (pair[0] + pair[1]) * 0.5);
    }
    Climb { from, y: heights }
}

fn climbs(flavor: Flavor, span: usize, rng: &mut Rng) -> Vec<Climb> {
    let level = PITCH.tan();
    let (first, last) = (14, span - 14);
    if flavor == Flavor::Jumps {
        let lip = rng.range(0.36, 0.42);
        let end = SWING as usize + RAMP;
        let slopes = (0..=end).map(|u| if u < first { level } else if u < 50 { -0.2 } else { -0.1 }).collect();
        let up = climb(0, 0.0, slopes, Some(lip));
        let start = end + GAP;
        let y = up.y[end] - flight::drop(lip, GAP as f32, LANDING);
        let slopes = (start..=span).map(|u| if u < start + 26 { LANDING.tan() } else { level }).collect();
        return vec![up, climb(start, y, slopes, None)];
    }
    let (rise, waves) = match flavor {
        Flavor::Stars => (4.0, 0.1),
        Flavor::Boosts => (-4.5, 0.08),
        _ => (0.0, 0.0),
    };
    let slopes = (0..=span)
        .map(|u| {
            if u < first || u > last {
                return level;
            }
            let rolling = u as f32 > SWING - 12.0 && (u as f32) < span as f32 - SWING + 12.0;
            SLOPE + if !rolling { 0.0 } else if (u / 18) % 2 == 0 { waves } else { -waves }
        })
        .collect();
    let mut whole = climb(0, 0.0, slopes, None);
    for (u, y) in whole.y.iter_mut().enumerate() {
        *y += rise * out_and_back(u as f32, span as f32);
    }
    vec![whole]
}

// Walks `pen` from the end of the trunk to the start of the next one, and makes a branch for each flavour between them
pub fn build(pen: &mut Pen, flavors: &[Flavor], rng: &mut Rng) -> (f32, Vec<Branch>) {
    let jumps = flavors.contains(&Flavor::Jumps);
    let span = if jumps { 200 + rng.below(8) } else { 138 + rng.below(20) };
    let length = span as f32;

    // Straight in the middle where one branch may have its jump
    let straight = if jumps { SWING as usize - 6..span - SWING as usize + 6 } else { 0..0 };
    let sweep = if rng.chance(0.5) { 1.0 / SWEEP } else { -1.0 / SWEEP };
    let mut turns: Vec<f32> =
        (0..=span).map(|i| if i < 21 || i > span - 21 || straight.contains(&i) { 0.0 } else { sweep }).collect();
    soften(&mut turns, 7, &mut Vec::new());
    let (start, start_yaw) = (pen.pos, pen.yaw);
    let mut spine = vec![(start, start_yaw)];
    for pair in turns.windows(2) {
        let turn = (pair[0] + pair[1]) * 0.5;
        pen.pos += heading(pen.yaw + turn * 0.5);
        pen.yaw += turn;
        spine.push((pen.pos, pen.yaw));
    }
    let fall = SLOPE * length;
    pen.pos.y += fall;

    let count = flavors.len();
    let reach = if count == 2 { rng.range(13.0, 15.0) } else { rng.range(14.0, 15.0) };
    let branches = flavors
        .iter()
        .enumerate()
        .map(|(lane, &flavor)| {
            let side = lane as f32 * 2.0 / (count - 1) as f32 - 1.0;
            let offset = offset(count, lane);
            let mut climbs = climbs(flavor, span, rng);
            let missing = fall - climbs[climbs.len() - 1].y[climbs[climbs.len() - 1].y.len() - 1];
            for c in &mut climbs {
                for (i, y) in c.y.iter_mut().enumerate() {
                    let u = (c.from + i) as f32;
                    *y += missing * 0.5 * (ease((u - 4.0) / 50.0) + ease((u - length + 54.0) / 50.0));
                }
            }
            let runs = climbs
                .iter()
                .map(|c| {
                    let points: Vec<Vec3> = c
                        .y
                        .iter()
                        .enumerate()
                        .map(|(i, y)| {
                            let (middle, yaw) = spine[c.from + i];
                            let across = offset + side * reach * out_and_back((c.from + i) as f32, length);
                            middle + Vec3::new(yaw.cos(), 0.0, yaw.sin()) * across + Vec3::Y * *y
                        })
                        .collect();
                    let to = c.from + c.y.len() - 1;
                    let ends = [(c.from == 0).then_some(start_yaw), (to == span).then_some(pen.yaw)];
                    let frames = trace(&points, ends.map(|yaw| yaw.map(|yaw| heading(yaw) * PITCH.cos() + Vec3::Y * PITCH.sin())));
                    Run { frames: shape(frames, flavor, ends[0].is_none(), ends[1].is_none()), from: c.from as f32, to: to as f32 }
                })
                .collect();
            Branch { flavor, offset, runs }
        })
        .collect();
    (length, branches)
}

// Slices a metre apart along a line of points. `ends` are the exact headings to leave and arrive with
fn trace(points: &[Vec3], ends: [Option<Vec3>; 2]) -> Vec<(Vec3, Vec3)> {
    let last = points.len() - 1;
    let ahead = |i: usize| (points[(i + 1).min(last)] - points[i.saturating_sub(1)]).normalize();
    let mut tangents: Vec<Vec3> = (0..=last).map(ahead).collect();
    if let Some(t) = ends[0] {
        tangents[0] = t;
    }
    if let Some(t) = ends[1] {
        tangents[last] = t;
    }
    let mut far = vec![0.0];
    for pair in points.windows(2) {
        far.push(far[far.len() - 1] + pair[0].distance(pair[1]));
    }
    let steps = far[last].round() as usize;
    let mut i = 0;
    (0..=steps)
        .map(|step| {
            let s = far[last] * step as f32 / steps as f32;
            while i + 2 < far.len() && far[i + 1] < s {
                i += 1;
            }
            let long = far[i + 1] - far[i];
            let t = ((s - far[i]) / long).clamp(0.0, 1.0);
            let (a, b) = (points[i], points[i + 1]);
            let (u, v) = (tangents[i] * long, tangents[i + 1] * long);
            let (t2, t3) = (t * t, t * t * t);
            let pos = a * (2.0 * t3 - 3.0 * t2 + 1.0) + u * (t3 - 2.0 * t2 + t) + b * (3.0 * t2 - 2.0 * t3) + v * (t3 - t2);
            (pos, tangents[i].lerp(tangents[i + 1], t).normalize())
        })
        .collect()
}

fn shape(line: Vec<(Vec3, Vec3)>, flavor: Flavor, lands: bool, jumps: bool) -> Vec<Frame> {
    let end = line.len() - 1;
    let yaw = |i: usize| line[i].1.x.atan2(-line[i].1.z);
    let mut turns: Vec<f32> = (0..=end)
        .map(|i| {
            let (a, b) = (i.saturating_sub(1), (i + 1).min(end));
            let turn = yaw(b) - yaw(a);
            (turn.sin().atan2(turn.cos())) / (b - a) as f32
        })
        .collect();
    soften(&mut turns, 2, &mut Vec::new());
    let own = match flavor {
        Flavor::Smash => 2.6,
        Flavor::Boosts => 1.9,
        _ => 1.2,
    };
    (0..=end)
        .map(|i| {
            let (s, left) = (i as f32, (end - i) as f32);
            let flat = if lands {
                mix(LANDING_FLAT, own, ramp(12.0, 40.0, s))
            } else {
                mix(FLAT, own, ramp(12.0, 36.0, s))
            };
            let flat = if jumps { flat + 0.6 * ramp(RAMP as f32, 0.0, left) } else { mix(FLAT, flat, ramp(10.0, 34.0, left)) };
            let steady = ramp(0.0, 14.0, s) * ramp(0.0, 14.0, left);
            let (pos, tangent) = line[i];
            slice(pos, yaw(i), tangent.y.asin(), lean(turns[i] * steady), flat)
        })
        .collect()
}
