use super::flight::glide;
use super::{Course, Lane};
use glam::{Vec2, Vec3, Vec3Swizzles};

// Metres from the middle of the mat to its edge, and to the outside of the padded rim round it
pub const MAT: f32 = 15.0;
pub const RIM: f32 = 18.0;
// Metres its cloth may come down
pub const SAGS: f32 = 4.0;
// Level metres from the lip of the ramp to its middle and on to the next lane, and how far it lies under both
const REACH: [f32; 2] = [32.0, 27.0];
const UNDER: [f32; 2] = [14.0, 11.5];
// Metres past its middle where it throws everyone, and metres into the next lane where they come down
pub const THROWN: f32 = 2.0;
pub const TOUCHDOWN: f32 = 10.0;
// Height of a rider's middle over what it lies on
const RIDE: f32 = 0.45;
// The way up to the next lane: seconds, how hard it is pulled back down, and the level speed it starts at
pub const UP_SECONDS: f32 = 2.0;
const UP_PULL: f32 = 20.0;
pub const UP_SPEED: f32 = 12.0;
// Kept free for the camera: metres on from its middle, to the side it watches from and up, and half the width
const VIEW: [[f32; 3]; 9] = [
    [-34.0, 14.0, 6.0],
    [-34.0, 29.0, 6.0],
    [-28.0, 24.0, 4.0],
    [-16.0, 30.0, 2.0],
    [-4.0, 36.0, 2.0],
    [8.0, 34.0, 4.0],
    [20.0, 26.0, 6.0],
    [-14.0, 18.0, 0.0],
    [4.0, 22.0, 0.0],
];
pub const VIEW_HALF: f32 = 9.0;

// A gigantic trampoline between two lanes: riders come down on it off the ramp of the first and are thrown up to the next
#[derive(Clone, Copy, Debug)]
pub struct Bounce {
    pub lane: usize,
    // Of the mat, at rest
    pub middle: Vec3,
    // Level, the way over it and the side the camera watches from
    pub ahead: Vec3,
    pub aside: Vec3,
}

// The way up from it to the next lane
pub struct Throw {
    pub from: Vec3,
    pub out: Vec3,
    pub to: Vec3,
    // Level, as it comes down
    pub into: Vec3,
}

impl Throw {
    pub fn at(&self, share: f32) -> Vec3 {
        let time = share * UP_SECONDS;
        let level = |v: Vec3| v.with_y(0.0);
        let way = glide(level(self.from), level(self.out) * UP_SECONDS, level(self.to), self.into * UP_SECONDS, share);
        way.with_y(self.from.y + self.out.y * time - 0.5 * UP_PULL * time * time)
    }
}

impl Bounce {
    // For the lane that ends at `lip`, going `ahead`
    pub fn new(lane: usize, lip: Vec3, ahead: Vec3, side: f32) -> Self {
        Self { lane, middle: lip + ahead * REACH[0] - Vec3::Y * UNDER[0], ahead, aside: ahead.cross(Vec3::Y) * side }
    }

    // Where the next lane starts
    pub fn next(&self) -> Vec3 {
        self.middle + self.ahead * REACH[1] + Vec3::Y * UNDER[1]
    }

    pub fn right(&self) -> Vec3 {
        self.ahead.cross(Vec3::Y)
    }

    // Level metres from the lip to the next lane
    pub fn long() -> f32 {
        REACH[0] + REACH[1]
    }

    // Where from its middle something is, level: to the right and on
    pub fn off(&self, pos: Vec3) -> Vec2 {
        (pos - self.middle).xz()
    }

    // Up to the lane after it, to come down `x` metres right of its middle
    pub fn throw(&self, next: &Lane, from: Vec3, x: f32) -> Throw {
        let f = next.frame(TOUCHDOWN);
        let to = f.point(x) + f.normal(x) * RIDE;
        let pace = (to - from).with_y(0.0).length() / UP_SECONDS;
        let out = self.ahead * UP_SPEED + Vec3::Y * ((to.y - from.y) / UP_SECONDS + 0.5 * UP_PULL * UP_SECONDS);
        Throw { from, out, to, into: f.tangent.with_y(0.0).normalize_or(self.ahead) * (2.0 * pace - UP_SPEED) }
    }

    // What the camera needs to see it from the side
    pub fn view(&self) -> impl Iterator<Item = Vec3> {
        let Self { middle, ahead, aside, .. } = *self;
        VIEW.into_iter().map(move |[on, out, up]| middle + ahead * on + aside * out + Vec3::Y * up)
    }
}

impl Course {
    // The trampoline at the end of this lane
    pub fn bounce_after(&self, lane: usize) -> Option<&Bounce> {
        self.bounce.as_ref().filter(|b| b.lane == lane)
    }
}

#[cfg(test)]
mod tests {
    use super::super::generate::generate;
    use super::*;

    #[test]
    fn trampolines_lie_between_two_quiet_lanes() {
        let mut with = Vec::new();
        for level in 1..=40 {
            let course = generate(level);
            let Some(b) = &course.bounce else { continue };
            with.push(level);
            let (before, after) = (&course.lanes[b.lane], &course.lanes[b.lane + 1]);
            assert!(before.jump && before.exits.len() == 1 && before.exits[0].lane == b.lane + 1, "level {level} has it at the wrong end");
            assert!(after.frames[0].pos.distance(b.next()) < 0.01, "level {level}: the next lane starts elsewhere");
            for l in &course.loops {
                assert!(l.lane != b.lane + 1 || l.from > 120.0, "level {level}: a loop right after it");
                assert!(l.lane != b.lane || l.to() < before.len() - 120.0, "level {level}: a loop right before it");
            }
            for l in &course.leaps {
                assert!(l.spot.lane != b.lane || l.spot.s + l.arc.reach < before.len() - 16.0, "level {level}: a row over the rim by the ramp");
                assert!(l.spot.lane != b.lane + 1 || l.spot.s > 40.0, "level {level}: a row over the rim where they come down");
            }
            let at = (before.start + before.len()) / course.length;
            println!("level {level}: at {at:.2}, {:.0} m up, {} loops, forks {:?}", b.middle.y, course.loops.len(), [before, after].map(|l| l.exits.len()));
            // Clear of every other pass of the slide, and high enough for its legs
            assert!(b.middle.y > 20.0, "level {level} has it {:.0} m up", b.middle.y);
            let way = b.throw(after, b.middle, 0.0);
            assert!(way.at(1.0).distance(way.to) < 0.01 && way.at(0.0).distance(b.middle) < 0.01);
            for (n, f) in course.lanes.iter().enumerate().flat_map(|(n, l)| l.frames.iter().map(move |f| (n, f))) {
                let off = f.pos - b.middle;
                let near = off.with_y(0.0).length() < RIM + f.half_width() + 1.0;
                assert!(!near || off.y.abs() > 9.0, "level {level}: lane {n} is {:.0} m from it and {:.0} m up", off.length(), off.y);
            }
        }
        println!("{with:?}");
        assert!(with[0] == 2 && (11..=17).contains(&with.len()), "{} levels of 40 have one", with.len());
    }
}
