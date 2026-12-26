use super::lagoon::PLAZA;
use crate::core::{Rgb, mix, ramp};
use crate::course::{Course, Ending, bounce, hole::RIM};
use crate::render::{Ball, HillMesh, HillVertex, mesh::pack};
use glam::{Vec2, Vec3, Vec3Swizzles};

// Built up ground starts this far from the middle of the slide
const CLEAR: f32 = 15.0;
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
const BASE: f32 = -7.0;
// The land comes up to the plaza round the pool at this height, and drops away for the water under it
const EDGE_OF_PLAZA: f32 = 0.35;
const UNDER_PLAZA: f32 = 11.0;
// A beach past the end: metres from the pool's middle to where it stands this high, and how much it falls a metre
const BEACH: f32 = 58.0;
const BEACH_HIGH: f32 = 1.8;
const BEACH_FALL: f32 = 0.09;
// Slides further than this from the end keep their hills, within so many metres of them
const HOMEWARD: f32 = 130.0;
const KEPT: f32 = 60.0;
// Level ground round the hole at the end, and how far out that has blended into the hills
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
    // Metres on the plan to the middle of the nearest slide
    pub near: f32,
}

struct Mark {
    pos: Vec3,
    half: f32,
}

// Ground that rises to just under the slide and follows it down to the sea
pub struct Hills {
    low: Vec2,
    cols: usize,
    rows: usize,
    end: Vec2,
    // The middle of the hole, if the level ends in one
    hole: Option<Vec3>,
    // Height and metres to the nearest slide
    spots: Vec<(f32, f32)>,
}

impl Hills {
    // `gap` is metres from the slide's floor down to the ground,
    // and with `beach` the land ends in the sea just past the end of the slide
    pub fn new(course: &Course, gap: f32, beach: bool) -> Self {
        let marks = marks(course);
        let (low, high) = marks.iter().fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(l, h), m| (l.min(m.pos.xz()), h.max(m.pos.xz())));
        let (low, high) = (low - REACH, high + REACH);
        let (cols, rows) = (((high.x - low.x) / CELL) as usize + 2, ((high.y - low.y) / CELL) as usize + 2);
        let hole = (course.ending == Ending::Hole).then_some(course.pool);
        let end = course.lanes.iter().filter(|l| l.exits.is_empty()).find_map(|l| l.frames.last());
        let sea = end.filter(|_| beach).map(|f| (course.pool - f.pos).xz().normalize_or(Vec2::Y));
        let spots = (0..cols * rows).map(|i| spot(&marks, course.pool, hole.is_some(), sea, low + Vec2::new((i % cols) as f32, (i / cols) as f32) * CELL, gap));
        Self { low, cols, rows, end: course.pool.xz(), hole, spots: spots.collect() }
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

    // Levels a round place at a height between those `span` gives, without a bank over the plaza
    pub fn terrace(&mut self, at: Vec2, radius: f32, y: f32) {
        for i in 0..self.spots.len() {
            let corner = self.low + Vec2::new((i % self.cols) as f32, (i / self.cols) as f32) * CELL;
            let out = corner.distance(at) - radius - CELL;
            if out < radius {
                let (own, near) = self.spots[i];
                let plaza = if self.hole.is_none() { own.max(EDGE_OF_PLAZA + corner.distance(self.end) - PLAZA - CELL * 0.3) } else { f32::MAX };
                self.spots[i].0 = mix(y, own, ramp(0.0, radius, out)).min(own + banked(near)).min(plaza);
            }
        }
    }

    // The lowest and highest a round place could be levelled at: down to its lowest ground, or up on a bank that stays
    // clear of the slide
    pub fn span(&self, at: Vec2, radius: f32) -> (f32, f32) {
        let low = self.footing(at, radius);
        let edge = (0..12).map(|i| at + Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_6) * (radius + CELL));
        (low, edge.map(|p| self.height(p) + banked(self.spots[self.cell(p).0].1 - CELL)).fold(f32::MAX, f32::min).max(low))
    }

    // Whether a round thing there would stand in the water or over the hole
    pub fn wet(&self, at: Vec2, radius: f32) -> bool {
        self.end.distance(at) < radius + 3.0 + if self.hole.is_some() { RIM } else { PLAZA } || self.footing(at, radius) < 0.6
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
                let (y, near) = at(x, z);
                let slope = Vec2::new(at(x + 1, z).0 - at(x.saturating_sub(1), z).0, at(x, z + 1).0 - at(x, z.saturating_sub(1)).0) / (2.0 * CELL);
                let normal = Vec3::new(-slope.x, 1.0, -slope.y).normalize();
                let plan = self.low + Vec2::new(x as f32, z as f32) * CELL;
                // Corners just inside the hole move out to its rim, which leaves it round
                let inside = self.hole.filter(|h| h.xz().distance(plan) < RIM);
                open.push(inside.is_some());
                let pos = inside.map_or(Vec3::new(plan.x, y, plan.y), |h| (h.xz() + (plan - h.xz()).normalize_or(Vec2::X) * RIM).extend(h.y).xzy());
                let s = soil(&Site { pos, near });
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

// How far ground may be built up at a distance from the slide's middle
fn banked(near: f32) -> f32 {
    (near - CLEAR).max(0.0)
}

fn marks(course: &Course) -> Vec<Mark> {
    let mut marks: Vec<Mark> = course.bounce.iter().map(|b| Mark { pos: b.middle - Vec3::Y * bounce::SAGS, half: bounce::RIM }).collect();
    for lane in &course.lanes {
        for f in lane.frames.iter().step_by(5) {
            marks.push(Mark { pos: f.pos, half: f.half_width() });
        }
        let Some(end) = lane.frames.last() else { continue };
        marks.push(Mark { pos: end.pos, half: end.half_width() });
        if let (true, Some(exit)) = (lane.jump, lane.exits.first()) {
            let to = course.lanes[exit.lane].frames[0].pos;
            marks.extend([0.25, 0.5, 0.75].map(|t| Mark { pos: end.pos.lerp(to, t), half: end.half_width() }));
        }
    }
    marks
}

fn spot(marks: &[Mark], pool: Vec3, hole: bool, sea: Option<Vec2>, at: Vec2, gap: f32) -> (f32, f32) {
    let (mut sum, mut weight, mut most) = (0.0, 0.0, f32::INFINITY);
    let (mut near, mut other) = (f32::INFINITY, f32::INFINITY);
    for m in marks {
        let far = m.pos.xz().distance_squared(at);
        let w = 1.0 / (far + PULL * PULL);
        sum += m.pos.y * w * w;
        weight += w * w;
        let far = far.sqrt();
        most = most.min(m.pos.y - gap + (far - m.half - FLAT).max(0.0) * BANK);
        near = near.min(far);
        if m.pos.xz().distance(pool.xz()) > HOMEWARD {
            other = other.min(far);
        }
    }
    let roll = ((at.x * 0.041).sin() + (at.y * 0.037 + 1.3).sin() + (at.x * 0.017 - at.y * 0.023).sin()) * ROLL / 3.0;
    let fall = ramp(SHOULDER, REACH - CELL * 2.0, near);
    let high = (sum / weight - gap + roll).min(most);
    let y = high + (BASE - high) * fall;
    let out = pool.xz().distance(at);
    let y = if hole {
        mix(pool.y, y, ramp(RIM + LEDGE, RIM + LEDGE + BLEND, out)).min(most)
    } else if out < PLAZA - UNDER_PLAZA {
        BASE
    } else {
        y.min(EDGE_OF_PLAZA + (out - PLAZA).max(0.0) * BANK)
    };
    let y = sea.map_or(y, |way| mix(y, y.min(BEACH_HIGH - ((at - pool.xz()).dot(way) - BEACH) * BEACH_FALL), ramp(KEPT, KEPT * 2.0, other)));
    (y, near)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::generate::generate;

    #[test]
    fn land_stays_under_the_slide() {
        for level in 1..=12 {
            let course = generate(level);
            let hills = Hills::new(&course, 9.0, level % 5 == 3);
            for f in course.lanes.iter().flat_map(|l| &l.frames) {
                for side in [-1.0, 0.0, 1.0] {
                    let p = f.pos + f.right * side * f.half_width();
                    let room = p.y - hills.height(p.xz());
                    assert!(room > 4.0, "level {level}: only {room} m over the land at {p}");
                }
            }
            if let Some(b) = &course.bounce {
                assert!(b.middle.y - hills.height(b.middle.xz()) > bounce::SAGS + 4.0, "level {level}: the land is in the trampoline");
            }
            let mesh = hills.mesh(|_| Soil { color: Rgb::hex(0), patchy: 0.0, path: Rgb::hex(0), inside: 0.0 });
            assert!(mesh.indices.len() / 3 < 40_000, "level {level}: {} triangles of land", mesh.indices.len() / 3);
            println!("level {level}: {} x {} corners, {} triangles, {} tiles", hills.cols, hills.rows, mesh.indices.len() / 3, mesh.tiles.len());
        }
    }
}
