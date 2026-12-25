use crate::render::{Builder, Paint};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

// Two faces meeting at less than this cosine keep a hard edge between them
const CREASE: f32 = 0.5;
// Studs between a print and what it is on. Less and a 16-bit depth buffer lets them flicker
pub const LIFT: f32 = 0.015;

struct Spot {
    core: Vec2,
    arm: Vec2,
    normal: Vec2,
}

// An outline seen from above, x across and y forwards. It starts at the front and runs round by +x
pub struct Ring {
    spots: Vec<Spot>,
    reach: Vec2,
    depth: f32,
}

impl Ring {
    pub fn rect(width: f32, depth: f32, round: f32, steps: usize) -> Self {
        let half = Vec2::new(width, depth) * 0.5;
        let core = half - Vec2::splat(round);
        let mut spots = Vec::new();
        for (corner, side) in [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)].into_iter().enumerate() {
            for step in 0..=steps {
                let turn = (corner as f32 + step as f32 / steps as f32) * FRAC_PI_2;
                let normal = Vec2::new(turn.sin(), turn.cos());
                spots.push(Spot { core: core * Vec2::from(side), arm: normal * round, normal });
            }
        }
        Self { spots, reach: Vec2::splat(round), depth: half.min_element() }
    }

    // `power` 2 is an ellipse, more is squarer
    pub fn oval(width: f32, depth: f32, power: f32, sides: usize) -> Self {
        let half = Vec2::new(width, depth) * 0.5;
        let spots = (0..sides).map(|i| {
            let turn = i as f32 / sides as f32 * TAU;
            let out = Vec2::new(turn.sin(), turn.cos());
            let share = (out / half).abs();
            let point = out * (share.x.powf(power) + share.y.powf(power)).powf(-1.0 / power);
            let p = (point / half).abs();
            let normal = Vec2::new(p.x.powf(power - 1.0) * out.x.signum(), p.y.powf(power - 1.0) * out.y.signum()) / half;
            Spot { core: Vec2::ZERO, arm: point, normal: normal.normalize() }
        });
        Self { spots: spots.collect(), reach: half, depth: half.min_element() }
    }

    // A point a share of the way round, evenly spaced, and which way it faces
    pub fn along(&self, share: f32) -> (Vec2, Vec2) {
        let count = self.spots.len();
        let spot = |i: usize| (self.at(&self.spots[i % count], 0.0), self.spots[i % count].normal);
        let length: f32 = (0..count).map(|i| spot(i).0.distance(spot(i + 1).0)).sum();
        let mut left = share.rem_euclid(1.0) * length;
        for i in 0..count {
            let ((a, from), (z, to)) = (spot(i), spot(i + 1));
            let step = a.distance(z);
            if left <= step {
                let t = left / step.max(1e-6);
                return (a.lerp(z, t), from.lerp(to, t).normalize());
            }
            left -= step;
        }
        spot(0)
    }

    fn at(&self, spot: &Spot, grow: f32) -> Vec2 {
        let short = (-self.reach.x - grow).max(0.0);
        let core = spot.core.signum() * (spot.core.abs() - Vec2::splat(short)).max(Vec2::ZERO);
        core + spot.arm * (Vec2::ONE + grow / self.reach).max(Vec2::ZERO)
    }
}

type Wall = (Vec2, Vec2, Option<Paint>);

fn walls(bands: &[(Paint, &[(f32, f32)])]) -> Vec<Wall> {
    let runs = bands.iter().flat_map(|(paint, profile)| profile.windows(2).map(|p| (p[0].into(), p[1].into(), Some(*paint))));
    runs.filter(|(from, to, _): &Wall| from.distance_squared(*to) > 1e-8).collect()
}

// Walls up a ring. A band is a paint and its profile of (grow, height), bottom to top; each starts where the last ended.
// Both ends are closed, and edges look round where the profile bends gently
pub fn loft(b: &mut Builder, ring: &Ring, bands: &[(Paint, &[(f32, f32)])]) {
    let mut walls = walls(bands);
    if let (Some(&(low, _, under)), Some(&(_, high, over))) = (walls.first(), walls.last()) {
        walls.insert(0, (Vec2::new(-ring.depth, low.y), low, under));
        walls.push((high, Vec2::new(-ring.depth, high.y), over));
    }
    raise(b, ring, &walls);
}

// A loft open at the top, for shoes and hats with something in them
pub fn cup(b: &mut Builder, ring: &Ring, bands: &[(Paint, &[(f32, f32)])]) {
    let mut walls = walls(bands);
    if let Some(&(low, _, under)) = walls.first() {
        walls.insert(0, (Vec2::new(-ring.depth, low.y), low, under));
    }
    raise(b, ring, &walls);
}

// A loft left open at both ends, for what goes round something else
pub fn hoop(b: &mut Builder, ring: &Ring, bands: &[(Paint, &[(f32, f32)])]) {
    raise(b, ring, &walls(bands));
}

// A wheel, a tin or a nozzle standing on its end, from a bottom radius to a top one
pub fn drum(b: &mut Builder, bottom: f32, top: f32, height: f32, bevel: f32, sides: usize) -> &mut Builder {
    let h = height * 0.5;
    let path = [(-bottom, -h), (-bevel, -h), (0.0, bevel - h), (top - bottom, h - bevel), (top - bottom - bevel, h), (-bottom, h)].map(Vec2::from);
    let walls: Vec<Wall> = path.windows(2).map(|p| (p[0], p[1], None)).collect();
    raise(b, &Ring::oval(bottom * 2.0, bottom * 2.0, 2.0, sides), &walls);
    b
}

// A cheap box with soft edges, in the paint at hand
pub fn chip(b: &mut Builder, size: Vec3, round: f32) -> &mut Builder {
    let (h, inner) = (size.y * 0.5, size.x.min(size.z) * -0.5);
    let path = [(inner, -h), (-round, -h), (0.0, round - h), (0.0, h - round), (-round, h), (inner, h)].map(Vec2::from);
    let walls: Vec<Wall> = path.windows(2).map(|p| (p[0], p[1], None)).collect();
    raise(b, &Ring::rect(size.x, size.z, round, 1), &walls);
    b
}

// Cheaper still, for thin things: only its upright corners are soft
pub fn plate(b: &mut Builder, size: Vec3, round: f32) -> &mut Builder {
    let (h, inner) = (size.y * 0.5, size.x.min(size.z) * -0.5);
    let path = [(inner, -h), (0.0, -h), (0.0, h), (inner, h)].map(Vec2::from);
    let walls: Vec<Wall> = path.windows(2).map(|p| (p[0], p[1], None)).collect();
    raise(b, &Ring::rect(size.x, size.z, round, 1), &walls);
    b
}

fn raise(b: &mut Builder, ring: &Ring, walls: &[Wall]) {
    let slope = |i: usize| {
        let edge = walls[i].1 - walls[i].0;
        Vec2::new(edge.y, -edge.x)
    };
    let blend = |i: usize, other: Option<usize>| {
        let own = slope(i);
        let near = other.map(slope).filter(|s| s.normalize().dot(own.normalize()) > CREASE);
        near.map_or(own, |s| own * own.length() + s * s.length()).normalize()
    };
    let count = ring.spots.len();
    for (i, &(from, to, paint)) in walls.iter().enumerate() {
        let low = blend(i, i.checked_sub(1));
        let high = blend(i, (i + 1 < walls.len()).then_some(i + 1));
        if let Some(paint) = paint {
            b.paint(paint);
        }
        b.surface(count, 1, |u, v| {
            let spot = &ring.spots[(u * count as f32).round() as usize % count];
            let (at, n) = if v == 0.0 { (from, low) } else { (to, high) };
            let p = ring.at(spot, at.x);
            (Vec3::new(p.x, at.y, p.y), Vec3::new(spot.normal.x * n.x, n.y, spot.normal.y * n.x))
        });
    }
}

// A free-form patch. `f` is seen from outside: u runs left to right and v bottom to top
pub fn sculpt(b: &mut Builder, cols: usize, rows: usize, f: &dyn Fn(f32, f32) -> Vec3) {
    const NUDGE: f32 = 0.004;
    b.surface(cols, rows, |u, v| {
        let up = v.clamp(NUDGE, 1.0 - NUDGE);
        let across = f(u + NUDGE, up) - f(u - NUDGE, up);
        let along = f(u, up + NUDGE) - f(u, up - NUDGE);
        (f(u, v), across.cross(along).normalize_or(Vec3::Y))
    });
}

// A round limb through points with their radii, its ends domed
pub fn tube(b: &mut Builder, path: &[(Vec3, f32)], sides: usize) {
    let tip = |end: (Vec3, f32), from: Vec3| (end.0 + (end.0 - from).normalize_or(Vec3::Y) * end.1 * 0.6, 0.0);
    let mut spine: Vec<(Vec3, f32)> = Vec::with_capacity(path.len() + 2);
    if path[0].1 > 0.0 {
        spine.push(tip(path[0], path[1].0));
    }
    spine.extend_from_slice(path);
    if path[path.len() - 1].1 > 0.0 {
        spine.push(tip(path[path.len() - 1], path[path.len() - 2].0));
    }
    let end = spine.len() - 1;
    let heading = |i: usize| (spine[(i + 1).min(end)].0 - spine[i.saturating_sub(1)].0).normalize_or(Vec3::Y);
    let mut side = heading(0).any_orthonormal_vector();
    let mut rings: Vec<(Vec3, Vec3, Vec3, f32)> = Vec::with_capacity(spine.len());
    for i in 0..=end {
        let way = heading(i);
        side = (side - way * side.dot(way)).normalize_or(way.any_orthonormal_vector());
        let (a, z) = (spine[i.saturating_sub(1)], spine[(i + 1).min(end)]);
        let taper = (a.1 - z.1) / a.0.distance(z.0).max(1e-4);
        rings.push((side, way.cross(side), way, taper));
    }
    b.surface(sides, end, |u, v| {
        let i = (v * end as f32).round() as usize;
        let ((center, radius), (x, y, way, taper)) = (spine[i], rings[i]);
        let turn = u * TAU;
        let out = x * turn.cos() + y * turn.sin();
        (center + out * radius, if radius == 0.0 { way * taper.signum() } else { (out + way * taper).normalize() })
    });
}

// A path for `tube` that bends from `a` towards `via` and ends at `z`
pub fn bend(a: Vec3, via: Vec3, z: Vec3, radii: (f32, f32), steps: usize) -> Vec<(Vec3, f32)> {
    (0..=steps).map(|i| {
        let t = i as f32 / steps as f32;
        (a.lerp(via, t).lerp(via.lerp(z, t), t), radii.0 + (radii.1 - radii.0) * t)
    }).collect()
}

pub fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

pub fn turned(x: f32, y: f32, z: f32, by: Quat) -> Affine3A {
    Affine3A::from_rotation_translation(by, Vec3::new(x, y, z))
}

// Both sides of the body: runs with -1 for the character's right and 1 for its left
pub fn sides(mut f: impl FnMut(f32)) {
    f(-1.0);
    f(1.0);
}

pub const HEAD: f32 = 0.6;
pub const HEAD_ROUND: f32 = 0.22;
const HEAD_POWER: f32 = 2.6;

pub fn head_ring(sides: usize) -> Ring {
    Ring::oval(HEAD * 2.0, HEAD * 2.0, HEAD_POWER, sides)
}

// How far the head's side is from its middle in a direction, 1 straight ahead
fn squareness(turn: f32) -> f32 {
    (turn.sin().abs().powf(HEAD_POWER) + turn.cos().abs().powf(HEAD_POWER)).powf(-1.0 / HEAD_POWER)
}

// A point over the head, `grow` off its surface. `v` climbs from `edge` up the side, over the brow and in to the crown
pub fn scalp(turn: f32, edge: f32, v: f32, grow: f32) -> Vec3 {
    const WALL: f32 = 0.45;
    const BROW: f32 = 0.8;
    let start = HEAD - HEAD_ROUND;
    let (out, y, tilt) = if v < WALL {
        (HEAD, edge + (start - edge) * v / WALL, 0.0)
    } else if v < BROW {
        let tilt = (v - WALL) / (BROW - WALL) * FRAC_PI_2;
        (start + HEAD_ROUND * tilt.cos(), start + HEAD_ROUND * tilt.sin(), tilt)
    } else {
        (start * (1.0 - (v - BROW) / (1.0 - BROW)), HEAD, FRAC_PI_2)
    };
    let out = (out + grow * tilt.cos()) * squareness(turn);
    Vec3::new(turn.sin() * out, y + grow * tilt.sin(), turn.cos() * out)
}

// Climbs of `scalp` for `hug`: up the side, round the brow and in to the crown
pub const CLIMB: [f32; 7] = [0.0, 0.2, 0.45, 0.57, 0.69, 0.8, 1.0];

// Hair and hoods that hug the head all the way round, from `edge(turn)` up through `climb`, `puff(turn, v)` thick
pub fn hug(b: &mut Builder, cols: usize, climb: &[f32], edge: &dyn Fn(f32) -> f32, puff: &dyn Fn(f32, f32) -> f32) {
    let at = |u: f32, v: f32| {
        let turn = u * TAU;
        let row = v * (climb.len() - 1) as f32;
        let i = (row as usize).min(climb.len() - 2);
        let v = climb[i] + (climb[i + 1] - climb[i]) * (row - i as f32);
        scalp(turn, edge(turn), v, puff(turn, v))
    };
    sculpt(b, cols, climb.len() - 1, &at);
    if climb[0] == 0.0 {
        b.surface(cols, 1, |u, v| {
            let turn = u * TAU;
            (scalp(turn, edge(turn), 0.0, 0.0).lerp(at(u, 0.0), v), Vec3::NEG_Y)
        });
    }
}

enum Place {
    Flat(Affine3A),
    Head,
}

// Something to print flat shapes on, just clear of the surface under it. Shapes are drawn as seen from the front
pub struct Sheet {
    place: Place,
    lift: f32,
    layer: u8,
}

impl Sheet {
    pub fn head(lift: f32) -> Self {
        Self { place: Place::Head, lift, layer: 1 }
    }

    // Looks along the frame's z
    pub fn flat(frame: Affine3A, lift: f32) -> Self {
        Self { place: Place::Flat(frame), lift, layer: 1 }
    }

    // The next layer up, for prints on prints
    pub fn over(&self) -> Self {
        let place = match self.place {
            Place::Flat(frame) => Place::Flat(frame),
            Place::Head => Place::Head,
        };
        Self { place, lift: self.lift + LIFT, layer: self.layer + 1 }
    }

    fn vertex(&self, b: &mut Builder, p: Vec2) -> u16 {
        match self.place {
            Place::Flat(frame) => {
                b.print(frame.transform_point3(p.extend(self.lift)), frame.transform_vector3(Vec3::Z), self.layer)
            }
            Place::Head => {
                let across = (p.x / HEAD).clamp(-0.98, 0.98).abs();
                let front = (1.0 - across.powf(HEAD_POWER)).powf(1.0 / HEAD_POWER);
                let normal = Vec3::new(across.powf(HEAD_POWER - 1.0) * p.x.signum(), 0.0, front.powf(HEAD_POWER - 1.0));
                let normal = normal.normalize();
                b.print(Vec3::new(p.x, p.y, front * HEAD) + normal * self.lift, normal, self.layer)
            }
        }
    }

    // Counterclockwise, and all of it in sight of its middle
    pub fn fan(&self, b: &mut Builder, outline: &[Vec2]) {
        let middle = outline.iter().copied().sum::<Vec2>() / outline.len() as f32;
        let middle = self.vertex(b, middle);
        let rim: Vec<u16> = outline.iter().map(|p| self.vertex(b, *p)).collect();
        for i in 0..rim.len() {
            b.triangle(middle, rim[i], rim[(i + 1) % rim.len()]);
        }
    }

    pub fn dot(&self, b: &mut Builder, x: f32, y: f32, radii: (f32, f32), sides: usize) {
        self.fan(b, &round(x, y, radii, sides));
    }

    pub fn boxy(&self, b: &mut Builder, x: f32, y: f32, width: f32, height: f32) {
        const BEND: f32 = 0.06;
        let (w, h) = (width * 0.5, height * 0.5);
        let cols = if matches!(self.place, Place::Head) { (width / BEND).ceil() as usize } else { 1 };
        self.strip(b, cols, &|t| {
            let x = x - w + width * t;
            (Vec2::new(x, y - h), Vec2::new(x, y + h))
        });
    }

    // Between two curves, `f` giving the lower and upper point as t runs left to right
    pub fn strip(&self, b: &mut Builder, cols: usize, f: &dyn Fn(f32) -> (Vec2, Vec2)) {
        let mut last = None;
        for c in 0..=cols {
            let (low, high) = f(c as f32 / cols as f32);
            let (low, high) = (self.vertex(b, low), self.vertex(b, high));
            if let Some((a, z)) = last {
                b.triangle(a, low, high).triangle(a, high, z);
            }
            last = Some((low, high));
        }
    }

    // A straight line with square ends
    pub fn bar(&self, b: &mut Builder, from: Vec2, to: Vec2, width: f32) {
        let side = (to - from).normalize_or(Vec2::X).perp() * width * 0.5;
        self.strip(b, 1, &|t| (from.lerp(to, t) - side, from.lerp(to, t) + side));
    }

    // A line with round ends
    pub fn stroke(&self, b: &mut Builder, path: &[Vec2], width: f32) {
        let end = path.len() - 1;
        let half = width * 0.5;
        let side = |i: usize| (path[(i + 1).min(end)] - path[i.saturating_sub(1)]).normalize_or(Vec2::X).perp() * half;
        self.strip(b, end, &|t| {
            let i = (t * end as f32).round() as usize;
            (path[i] - side(i), path[i] + side(i))
        });
        for (at, side) in [(path[0], side(0)), (path[end], -side(end))] {
            let cap: Vec<Vec2> = (0..=4).map(|i| at + Vec2::from_angle(i as f32 * TAU / 8.0).rotate(side)).collect();
            self.fan(b, &cap);
        }
    }
}

pub fn round(x: f32, y: f32, radii: (f32, f32), sides: usize) -> Vec<Vec2> {
    (0..sides).map(|i| {
        let turn = i as f32 / sides as f32 * TAU;
        Vec2::new(x + turn.cos() * radii.0, y + turn.sin() * radii.1)
    }).collect()
}

pub fn star(x: f32, y: f32, radius: f32, points: usize, waist: f32) -> Vec<Vec2> {
    (0..points * 2).map(|i| {
        let turn = FRAC_PI_2 + i as f32 / points as f32 * TAU * 0.5;
        Vec2::new(x, y) + Vec2::from_angle(turn) * radius * if i % 2 == 0 { 1.0 } else { waist }
    }).collect()
}

pub fn flower(x: f32, y: f32, size: f32, spin: f32) -> Vec<Vec2> {
    (0..20).map(|i| {
        let turn = i as f32 / 20.0 * TAU;
        Vec2::new(x, y) + Vec2::from_angle(turn + spin) * size * (0.62 + 0.38 * (turn * 2.5).cos().abs())
    }).collect()
}

pub fn heart(x: f32, y: f32, size: f32) -> Vec<Vec2> {
    (0..24).map(|i| {
        let t = i as f32 / 24.0 * TAU;
        let across = t.sin().powi(3);
        let up = (13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos()) / 16.0;
        Vec2::new(x - across * size, y + up * size)
    }).collect()
}

// A soft curve through points, for strokes and tubes
pub fn smooth(points: &[Vec2]) -> Vec<Vec2> {
    const STEPS: usize = 4;
    let end = points.len() - 1;
    let mut path = vec![points[0]];
    for i in 0..end {
        let (a, b, c, d) = (points[i.saturating_sub(1)], points[i], points[i + 1], points[(i + 2).min(end)]);
        for step in 1..=STEPS {
            let t = step as f32 / STEPS as f32;
            let curve = (c - a) * t + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t * t + (b * 3.0 - a - c * 3.0 + d) * t * t * t;
            path.push(b + curve * 0.5);
        }
    }
    path
}

// Points along an arc like a smile: `sag` below the ends in the middle
pub fn arc(x: f32, y: f32, width: f32, sag: f32, steps: usize) -> Vec<Vec2> {
    (0..=steps).map(|i| {
        let t = i as f32 / steps as f32 * 2.0 - 1.0;
        Vec2::new(x + t * width * 0.5, y - sag * (1.0 - t * t))
    }).collect()
}
