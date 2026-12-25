use crate::core::{Rgb, mix, ramp};
use crate::course::{Course, Ending};
use crate::render::{Ball, HillMesh, HillVertex, mesh::pack};
use glam::{Vec2, Vec3, Vec3Swizzles};

// Metres between corners, and corners along a tile
const CELL: f32 = 9.0;
const TILE: usize = 8;
// Metres past the outermost slide that the land reaches, and from the slide where it starts to fall away
const REACH: f32 = 270.0;
const SHOULDER: f32 = 70.0;
// Under a slide the land stays flat this much wider than it, then may rise this much a metre
const FLAT: f32 = 6.0;
const BANK: f32 = 0.45;
// How much more the nearest slide counts than others when it sets the height
const PULL: f32 = 26.0;
// Rolling ground, metres up and down
const ROLL: f32 = 2.2;
// The bay round the pool at the end
pub const BAY: f32 = 62.0;
const BAY_FLOOR: f32 = -7.0;
const BASE: f32 = -7.0;
// The mouth of the hole at the end, the level ground round it and how far out that has blended into the hills
const RIM: f32 = 22.0;
const LEDGE: f32 = 15.0;
const BLEND: f32 = 45.0;
// Steps a metre the edge of a path is kept in, and what its byte is there
const FINE: f32 = 6.0;
const EDGE: f32 = 128.0;

// What the ground looks like at a spot: its colour, how patchy it is from 0 to 1, a path's colour and metres inside it
#[derive(Clone, Copy)]
pub struct Soil {
    pub color: Rgb,
    pub patchy: f32,
    pub path: Rgb,
    pub inside: f32,
}

// A spot on the land
#[derive(Clone, Copy)]
pub struct Site {
    pub pos: Vec3,
    // 1 is level
    pub level: f32,
    // Metres on the plan to the middle of the nearest slide, and along the course there
    pub near: f32,
    pub at: f32,
}

struct Mark {
    pos: Vec3,
    half: f32,
    at: f32,
}

// Ground that rises to just under the slide and follows it down to the sea
pub struct Hills {
    low: Vec2,
    cols: usize,
    rows: usize,
    // The middle of the hole, if the level ends in one
    hole: Option<Vec3>,
    // Height, metres to the nearest slide and along the course there
    spots: Vec<(f32, f32, f32)>,
}

impl Hills {
    // `gap` is metres from the slide's floor down to the ground
    pub fn new(course: &Course, gap: f32) -> Self {
        let marks = marks(course);
        let (low, high) = marks.iter().fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(l, h), m| (l.min(m.pos.xz()), h.max(m.pos.xz())));
        let (low, high) = (low - REACH, high + REACH);
        let (cols, rows) = (((high.x - low.x) / CELL) as usize + 2, ((high.y - low.y) / CELL) as usize + 2);
        let hole = (course.ending == Ending::Hole).then_some(course.pool);
        let spots = (0..cols * rows).map(|i| spot(&marks, course.pool, hole.is_some(), low + Vec2::new((i % cols) as f32, (i / cols) as f32) * CELL, gap));
        Self { low, cols, rows, hole, spots: spots.collect() }
    }

    fn cell(&self, at: Vec2) -> (usize, Vec2) {
        let p = ((at - self.low) / CELL).clamp(Vec2::ZERO, Vec2::new(self.cols as f32 - 1.01, self.rows as f32 - 1.01));
        let (x, z) = (p.x as usize, p.y as usize);
        (z * self.cols + x, p - Vec2::new(x as f32, z as f32))
    }

    // On the triangles as they are drawn
    pub fn height(&self, at: Vec2) -> f32 {
        let (i, f) = self.cell(at);
        let [a, b, c, d] = [i, i + 1, i + self.cols, i + self.cols + 1].map(|i| self.spots[i].0);
        if f.x > f.y { a + (b - a) * f.x + (d - b) * f.y } else { a + (d - c) * f.x + (c - a) * f.y }
    }

    // Levels a round place, never higher than the lowest ground there, and says how high it is now
    pub fn terrace(&mut self, at: Vec2, radius: f32) -> f32 {
        let y = self.footing(at, radius);
        for i in 0..self.spots.len() {
            let corner = self.low + Vec2::new((i % self.cols) as f32, (i / self.cols) as f32) * CELL;
            let out = corner.distance(at) - radius - CELL;
            if out < radius {
                self.spots[i].0 = mix(y, self.spots[i].0, ramp(0.0, radius, out));
            }
        }
        y
    }

    // Whether a round thing there would stand in the water or over the hole
    pub fn wet(&self, at: Vec2, radius: f32) -> bool {
        self.hole.is_some_and(|h| h.xz().distance(at) < RIM + radius + 3.0) || self.footing(at, radius) < 0.6
    }

    pub fn site(&self, at: Vec2) -> Site {
        let (i, _) = self.cell(at);
        let (_, near, along) = self.spots[i];
        let slope = Vec2::new(self.height(at + Vec2::X * CELL) - self.height(at - Vec2::X * CELL), self.height(at + Vec2::Y * CELL) - self.height(at - Vec2::Y * CELL)) / (2.0 * CELL);
        Site { pos: Vec3::new(at.x, self.height(at), at.y), level: 1.0 / (1.0 + slope.length_squared()).sqrt(), near, at: along }
    }

    // The lowest ground under a round thing, so that no side of it hangs in the air
    pub fn footing(&self, at: Vec2, radius: f32) -> f32 {
        (0..8).map(|i| self.height(at + Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * radius)).fold(self.height(at), f32::min)
    }

    pub fn mesh(&self, soil: impl Fn(&Site) -> Soil) -> HillMesh {
        let mut mesh = HillMesh::default();
        let mut open = Vec::with_capacity(self.spots.len());
        let at = |x: usize, z: usize| self.spots[z.min(self.rows - 1) * self.cols + x.min(self.cols - 1)];
        for z in 0..self.rows {
            for x in 0..self.cols {
                let (y, near, along) = at(x, z);
                let slope = Vec2::new(at(x + 1, z).0 - at(x.saturating_sub(1), z).0, at(x, z + 1).0 - at(x, z.saturating_sub(1)).0) / (2.0 * CELL);
                let normal = Vec3::new(-slope.x, 1.0, -slope.y).normalize();
                let plan = self.low + Vec2::new(x as f32, z as f32) * CELL;
                // Corners just inside the hole move out to its rim, which leaves it round
                let inside = self.hole.filter(|h| h.xz().distance(plan) < RIM);
                open.push(inside.is_some());
                let pos = inside.map_or(Vec3::new(plan.x, y, plan.y), |h| (h.xz() + (plan - h.xz()).normalize_or(Vec2::X) * RIM).extend(h.y).xzy());
                let s = soil(&Site { pos, level: normal.y, near, at: along });
                mesh.verts.push(HillVertex {
                    pos: pos.to_array(),
                    normal: pack(normal),
                    color: s.color.alpha((s.patchy * 255.0) as u8).0,
                    path: s.path.alpha((EDGE + s.inside * FINE).clamp(0.0, 255.0) as u8).0,
                });
            }
        }
        for z in (0..self.rows - 1).step_by(TILE) {
            for x in (0..self.cols - 1).step_by(TILE) {
                let from = mesh.indices.len();
                for (z, x) in (z..(z + TILE).min(self.rows - 1)).flat_map(|z| (x..(x + TILE).min(self.cols - 1)).map(move |x| (z, x))) {
                    let i = z * self.cols + x;
                    let corners = [i, i + 1, i + self.cols, i + self.cols + 1];
                    if corners.iter().any(|&c| self.spots[c].0 > BASE * 0.6) {
                        let [a, b, c, d] = corners.map(|c| c as u32);
                        for t in [[a, d, b], [a, c, d]] {
                            if !t.iter().all(|&c| open[c as usize]) {
                                mesh.indices.extend(t);
                            }
                        }
                    }
                }
                if mesh.indices.len() > from {
                    let points = mesh.indices[from..].iter().map(|&i| Vec3::from(mesh.verts[i as usize].pos));
                    let ball = Ball::round(points.collect::<Vec<_>>().into_iter());
                    mesh.tiles.push((ball, from as i32..mesh.indices.len() as i32));
                }
            }
        }
        mesh
    }
}

fn marks(course: &Course) -> Vec<Mark> {
    let mut marks = Vec::new();
    for lane in &course.lanes {
        for (i, f) in lane.frames.iter().enumerate().step_by(5) {
            marks.push(Mark { pos: f.pos, half: f.half_width(), at: lane.start + i as f32 * lane.scale });
        }
        let Some(end) = lane.frames.last() else { continue };
        let at = lane.start + lane.len() * lane.scale;
        marks.push(Mark { pos: end.pos, half: end.half_width(), at });
        if let (true, Some(exit)) = (lane.jump, lane.exits.first()) {
            let to = course.lanes[exit.lane].frames[0].pos;
            marks.extend([0.25, 0.5, 0.75].map(|t| Mark { pos: end.pos.lerp(to, t), half: end.half_width(), at }));
        }
    }
    marks
}

fn spot(marks: &[Mark], pool: Vec3, hole: bool, at: Vec2, gap: f32) -> (f32, f32, f32) {
    let (mut sum, mut weight, mut most) = (0.0, 0.0, f32::INFINITY);
    let (mut near, mut along) = (f32::INFINITY, 0.0);
    for m in marks {
        let far = m.pos.xz().distance_squared(at);
        let w = 1.0 / (far + PULL * PULL);
        sum += m.pos.y * w * w;
        weight += w * w;
        let far = far.sqrt();
        most = most.min(m.pos.y - gap + (far - m.half - FLAT).max(0.0) * BANK);
        if far < near {
            (near, along) = (far, m.at);
        }
    }
    let roll = ((at.x * 0.041).sin() + (at.y * 0.037 + 1.3).sin() + (at.x * 0.017 - at.y * 0.023).sin()) * ROLL / 3.0;
    let fall = ramp(SHOULDER, REACH - CELL * 2.0, near);
    let high = (sum / weight - gap + roll).min(most);
    let y = high + (BASE - high) * fall;
    let out = pool.xz().distance(at);
    let y = if hole { mix(pool.y, y, ramp(RIM + LEDGE, RIM + LEDGE + BLEND, out)).min(most) } else { y.min(BAY_FLOOR + (out - BAY).max(0.0) * BANK) };
    (y, near, along)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::generate::generate;

    #[test]
    fn land_stays_under_the_slide() {
        for level in 1..=12 {
            let course = generate(level);
            let hills = Hills::new(&course, 9.0);
            for f in course.lanes.iter().flat_map(|l| &l.frames) {
                for side in [-1.0, 0.0, 1.0] {
                    let p = f.pos + f.right * side * f.half_width();
                    let room = p.y - hills.height(p.xz());
                    assert!(room > 4.0, "level {level}: only {room} m over the land at {p}");
                }
            }
            let mesh = hills.mesh(|_| Soil { color: Rgb::hex(0), patchy: 0.0, path: Rgb::hex(0), inside: 0.0 });
            assert!(mesh.indices.len() / 3 < 40_000, "level {level}: {} triangles of land", mesh.indices.len() / 3);
            println!("level {level}: {} x {} corners, {} triangles, {} tiles", hills.cols, hills.rows, mesh.indices.len() / 3, mesh.tiles.len());
        }
    }
}
