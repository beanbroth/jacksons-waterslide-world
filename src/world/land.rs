use crate::core::Rgb;
use crate::course::{Course, STEP};
use glam::{Vec2, Vec3, Vec3Swizzles};

const SIDE: usize = 512;
// Metres of ground mapped past the slide on every side
const ROUND: f32 = 90.0;
// How far off the map tells apart, in metres. Mirrored in shaders/sea.frag
const STREET_REACH: f32 = 64.0;
const SHORE_REACH: f32 = 32.0;
const COARSE: usize = 128;
const APART: usize = 3;
// The slide's own half width that the street's fits. A wider slide widens the street
const NARROW: f32 = 5.0;
// Metres from one dash of the lane lines to the next
const DASHES: f32 = 14.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ground {
    Sea,
    Land(Land),
}

// What the ground is painted with. The slide's street winds below it, with a grid of blocks all round
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Land {
    pub street: Rgb,
    pub walk: Rgb,
    // The blocks between streets, and what grows in a park
    pub lot: Rgb,
    pub green: Rgb,
    // 0 to 1: how clear the lines on the street are, how much of the grid there is and how built up its blocks are
    pub lines: f32,
    pub grid: f32,
    pub roofs: f32,
}

struct Point {
    at: Vec2,
    wide: f32,
    // Share of the way down the course
    share: f32,
}

// The ground from above. Red: metres to the middle of the slide's street. Green: metres past the shore, land below the
// middle value. Blue: the same for parks. Alpha: a wave along the street that its dashes follow
#[derive(Default)]
pub struct LandMap {
    pub side: usize,
    pub corner: Vec2,
    pub size: f32,
    pub texels: Vec<u8>,
    points: Vec<Point>,
}

impl LandMap {
    pub fn build(&mut self, course: &Course) {
        self.points.clear();
        for lane in &course.lanes {
            let share = |s: f32| (lane.start + s * lane.scale) / course.length;
            for (i, f) in lane.frames.iter().enumerate().step_by(APART) {
                self.points.push(Point { at: f.pos.xz(), wide: (f.half_width() - NARROW).max(0.0), share: share(i as f32 * STEP) });
            }
            let Some(end) = lane.frames.last().filter(|_| lane.jump) else { continue };
            let next = lane.exits.first().map_or(course.pool, |e| course.lanes[e.lane].frames[0].pos);
            let steps = (end.pos.distance(next) / 3.0) as usize;
            self.points.extend((0..steps).map(|i| {
                let at = end.pos.lerp(next, i as f32 / steps as f32).xz();
                Point { at, wide: 0.0, share: share(lane.len()) }
            }));
        }
        let low = self.points.iter().fold(Vec2::INFINITY, |l, p| l.min(p.at));
        let high = self.points.iter().fold(Vec2::NEG_INFINITY, |h, p| h.max(p.at));
        self.size = (high - low).max_element() + ROUND * 2.0;
        self.corner = low.midpoint(high) - Vec2::splat(self.size * 0.5);
        self.side = SIDE;
        self.texels.clear();
        self.texels.resize(SIDE * SIDE * 4, 0);
        self.texels.iter_mut().step_by(4).for_each(|t| *t = 255);
        self.pave();
    }

    fn pave(&mut self) {
        let texel = self.size / SIDE as f32;
        let mut nearest = vec![STREET_REACH; SIDE * SIDE];
        for (i, p) in self.points.iter().enumerate() {
            let at = (p.at - self.corner) / texel - 0.5;
            let reach = (STREET_REACH + p.wide) / texel;
            let span = |c: f32| ((c - reach).ceil().max(0.0) as usize, ((c + reach) as usize).min(SIDE - 1));
            let ((x0, x1), (y0, y1)) = (span(at.x), span(at.y));
            let wave = 1.0 - ((i * APART) as f32 * STEP / DASHES).fract() * 2.0;
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let far = Vec2::new(x as f32, y as f32).distance(at) * texel - p.wide;
                    let n = y * SIDE + x;
                    if far < nearest[n] {
                        nearest[n] = far;
                        self.texels[n * 4] = (far.max(0.0) / STREET_REACH * 255.0) as u8;
                        self.texels[n * 4 + 3] = (wave.abs() * 255.0) as u8;
                    }
                }
            }
        }
    }

    // Raises a channel to `value`, metres inside a shape, where that is more than it has
    fn shape(&mut self, channel: usize, value: impl Fn(Vec2) -> f32) {
        let step = self.size / COARSE as f32;
        let grid: Vec<f32> = (0..=COARSE)
            .flat_map(|y| (0..=COARSE).map(move |x| Vec2::new(x as f32, y as f32)))
            .map(|p| value(self.corner + p * step).clamp(-SHORE_REACH, SHORE_REACH))
            .collect();
        let shrink = COARSE as f32 / SIDE as f32;
        for y in 0..SIDE {
            for x in 0..SIDE {
                let (u, v) = ((x as f32 + 0.5) * shrink, (y as f32 + 0.5) * shrink);
                let (i, j) = (u as usize, v as usize);
                let row = |j: usize| {
                    let (a, b) = (grid[j * (COARSE + 1) + i], grid[j * (COARSE + 1) + i + 1]);
                    a + (b - a) * u.fract()
                };
                let (a, b) = (row(j), row(j + 1));
                let value = ((a + (b - a) * v.fract()) / SHORE_REACH * 127.0 + 128.0) as u8;
                let texel = &mut self.texels[(y * SIDE + x) * 4 + channel];
                *texel = (*texel).max(value);
            }
        }
    }

    // Metres into the ground nearest to a stretch of the slide, given as shares of the way down, less `margin`
    fn beside(points: &[Point], at: Vec2, stretch: (f32, f32), margin: f32) -> f32 {
        let (mut inside, mut outside) = (f32::MAX, f32::MAX);
        for p in points.iter().step_by(2) {
            let far = p.at.distance_squared(at);
            let best = if (stretch.0..stretch.1).contains(&p.share) { &mut inside } else { &mut outside };
            *best = best.min(far);
        }
        (outside.sqrt() - inside.sqrt()) * 0.5 - margin
    }

    // Water under a stretch of the slide and out to the horizon beside it
    pub fn flood(&mut self, stretch: (f32, f32)) {
        let points = std::mem::take(&mut self.points);
        self.shape(1, |at| Self::beside(&points, at, stretch, 0.0));
        self.points = points;
    }

    pub fn plant(&mut self, stretch: (f32, f32)) {
        let points = std::mem::take(&mut self.points);
        self.shape(2, |at| Self::beside(&points, at, stretch, 0.0));
        self.points = points;
    }

    // A round pond and a round park
    pub fn dig(&mut self, middle: Vec3, radius: f32) {
        self.shape(1, |at| radius - at.distance(middle.xz()));
    }

    pub fn sow(&mut self, middle: Vec3, radius: f32) {
        self.shape(2, |at| radius - at.distance(middle.xz()));
    }

    // Everything on the side of a line that `out` points to is water
    pub fn shore(&mut self, on: Vec3, out: Vec3) {
        let out = out.xz().normalize_or(Vec2::X);
        self.shape(1, |at| (at - on.xz()).dot(out));
    }

    fn read(&self, at: Vec3, channel: usize) -> f32 {
        let p = (at.xz() - self.corner) / self.size * self.side as f32;
        let spot = p.clamp(Vec2::ZERO, Vec2::splat(self.side.saturating_sub(1) as f32)).as_uvec2();
        self.texels.get((spot.y as usize * self.side + spot.x as usize) * 4 + channel).map_or(0.0, |t| *t as f32)
    }

    // Metres past the shore, up to 32, and below 0 on land
    pub fn water(&self, at: Vec3) -> f32 {
        (self.read(at, 1) - 128.0) / 127.0 * SHORE_REACH
    }

    pub fn park(&self, at: Vec3) -> f32 {
        (self.read(at, 2) - 128.0) / 127.0 * SHORE_REACH
    }
}
