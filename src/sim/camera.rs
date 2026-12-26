use super::over::Over;
use super::round::Round;
use super::{Mode, Rider};
use crate::core::{Spring, SpringVec3, Tune, mix, ramp, wave};
use crate::course::hole::DEPTH;
use crate::course::{Course, Frame, Hole, Spot, Step};
use crate::fx::Shake;
use crate::render::View;
use glam::{Quat, Vec3};

const NEAREST: f32 = 7.6;
// Height over the slide as a share of the distance back, on a wide screen and on the tallest
const HIGH: f32 = 0.46;
const HIGHEST: f32 = 0.6;
// The far road sits this share of half the screen above its middle
const HORIZON: f32 = 0.38;
// Metres across the slide that have to fit at the rider on a narrow screen
const ACROSS: f32 = 8.2;
// Half the height seen a metre away, on a 16:9 screen and at most
const TALL: f32 = 0.52;
const TALLEST: f32 = 0.74;
const WIDE: f32 = 1.78;
// How much of the rider's steering the camera moves with, on a wide screen and on a narrow one
const FOLLOW: f32 = 0.6;
const FOLLOW_NARROW: f32 = 0.9;
const AHEAD: f32 = 24.0;
// On wings it looks further ahead, from further back
const SOAR_AHEAD: f32 = 46.0;
const SOAR_BACK: f32 = 1.08;
// Share of a jump over the rim that the camera goes up with
const RISE: f32 = 0.6;
// How far the view turns from the rider's way to the road ahead
const GLANCE: f32 = 0.7;
const GLANCE_NARROW: f32 = 0.25;
const POOL_BACK: f32 = 7.0;
const POOL_HIGH: f32 = 3.8;
// Metres from the middle the eye stays within, clear of the big floats round the edge
const POOL_CLEAR: f32 = 12.0;
// Down the hole the eye hangs over and behind the rider and looks this far below them
const FALL_BACK: f32 = 3.8;
const FALL_HIGH: f32 = 6.2;
const FALL_LOOK: f32 = 3.0;
// Metres it stays off the rider, whom it swings past on the way to the restaurant
const FALL_NEAR: f32 = 4.5;
// Metres it stays off the rock
const FALL_CLEAR: f32 = 1.1;
// At the bottom, metres back from the middle of the cave and up off its floor, on a wide screen and on a narrow one. It
// looks at a spot in front of the restaurant and drifts from side to side
const CAVE_BACK: [f32; 2] = [9.4, 12.8];
const CAVE_HIGH: [f32; 2] = [2.8, 3.6];
const CAVE_LOOK: Vec3 = Vec3::new(0.0, 2.9, -5.0);
const CAVE_DRIFT: f32 = 1.4;
// It starts its swing there this many metres above the floor and has it done by the second. The eye hurries, and the look
// more, or it would stare at bare floor
const SWING: [f32; 2] = [11.0, 0.0];
const HURRY: [f32; 2] = [1.4, 2.4];
// Down there the rider is never further from the middle of the view than this share of the way to its edge
const SIGHT: f32 = 0.72;
// From this far off the eye eases into an arch's opening: metres above the slide's floor, and a share of half its width
const DUCK: f32 = 18.0;
const DUCK_HIGH: f32 = 4.5;
const DUCK_WIDE: f32 = 0.45;
const RUSH: f32 = 0.012;
// Share the view widens by at top speed
const WIDEN: f32 = 0.12;
const ROLL: f32 = 0.09;
// How much more of the height it sees a metre away from beside a loop or a trampoline, on a wide screen and on a narrow one
const ROUND: [f32; 2] = [0.05, 0.14];

const ANCHOR: Tune = Tune::new(1.7, 1.0);
const OFFSET: Tune = Tune::new(1.1, 0.95);
const LOOK: Tune = Tune::new(1.2, 1.0);
const ZOOM: Tune = Tune::new(1.0, 0.85);
const TILT: Tune = Tune::new(0.8, 1.0);
const THUMP: Tune = Tune::new(2.6, 0.45);
const SWOOP: Tune = Tune::new(0.42, 1.0);
const SWOOP_FROM: f32 = 2.7;
// Radians a second round the pool: quickly to the rider's face, then slowly on
const ORBIT_FAST: f32 = 0.75;
const ORBIT: f32 = 0.18;
const ORBIT_FACE: f32 = 2.4;

pub struct Camera {
    // Metres across the slide that the screen's short side covers at the rider
    pub span: f32,
    anchor: SpringVec3,
    offset: SpringVec3,
    // The way it looks
    look: SpringVec3,
    fov: Spring,
    roll: Spring,
    thump: Spring,
    swoop: Spring,
    orbit: f32,
    round: Round,
    over: Over,
    last: Vec3,
    was: Mode,
    fresh: bool,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            span: 9.0,
            anchor: SpringVec3::default(),
            offset: SpringVec3::default(),
            look: SpringVec3::default(),
            fov: Spring::default(),
            roll: Spring::default(),
            thump: Spring::default(),
            swoop: Spring::default(),
            orbit: 0.0,
            round: Round::default(),
            over: Over::default(),
            last: Vec3::ZERO,
            was: Mode::Slide,
            fresh: true,
        }
    }
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z).normalize_or(Vec3::NEG_Z)
}

// Where arches stand over the slide: the start, the mouths of each fork's branches, before a loop and the finish
pub fn arches(course: &Course) -> impl Iterator<Item = (Spot, Frame)> {
    let ends = course.lanes.iter().enumerate().filter(|(_, l)| l.exits.is_empty()).map(|(lane, l)| (lane, l.len() - 1.0));
    let forks = course.lanes.iter().filter(|l| l.exits.len() > 1).flat_map(|l| &l.exits).map(|e| (e.lane, 2.0));
    let spots = [(0, 16.0)].into_iter().chain(forks).chain(ends).map(|(lane, s)| Spot { lane, s, x: 0.0 });
    spots.chain(course.loop_arch()).map(|spot| (spot, course.frame(spot)))
}

// How far the eye has to move to go under the arches near it
fn duck(course: &Course, rider: &Rider, eye: Vec3) -> Vec3 {
    let mut by = Vec3::ZERO;
    for (spot, f) in arches(course) {
        let (off, half) = (eye - f.pos, f.half_width());
        let (x, y) = (off.dot(f.right), off.dot(f.up));
        // A lane that winds back comes level with its own arch again, far to the side
        let near = ramp(DUCK, 1.0, off.dot(f.tangent).abs()) * ramp(2.6, 1.7, x.abs() / half) * ramp(20.0, 13.0, y.abs());
        if near <= 0.0 {
            continue;
        }
        let coming = course.lanes[rider.spot.lane].exits.iter().any(|e| e.lane == spot.lane);
        let own = match rider.spot.lane == spot.lane {
            true => 1.0,
            false if coming => ramp(1.15, 0.95, (rider.pos - f.pos).dot(f.right).abs() / half),
            false => 0.0,
        };
        let room = half * DUCK_WIDE;
        by += (f.right * (x.clamp(-room, room) - x) + f.up * (y.min(DUCK_HIGH) - y)) * near * own;
    }
    by
}

impl Camera {
    // Straight to its place on the next frame with nothing carried over, then a swoop round from the rider's face
    pub fn cut(&mut self, rider: &Rider) {
        *self = Self { span: self.span, last: rider.pos, swoop: Spring::at(SWOOP_FROM), ..Self::default() };
    }

    // Where the road goes, a second ahead. Off the end of a ramp it is the landing
    fn road(course: &Course, rider: &Rider) -> Vec3 {
        if let Some(to) = rider.wings.as_ref().and_then(|w| w.over_gap()) {
            return to;
        }
        if let Some(flight) = &rider.flight {
            return flight.to + rider.along * AHEAD * 0.4 * flight.share();
        }
        let ahead = if rider.mode == Mode::Soar { SOAR_AHEAD } else { AHEAD };
        match course.advance(rider.spot, ahead) {
            Step::On(spot) => {
                let f = course.frame(spot);
                f.pos + f.right * spot.x * 0.3
            }
            Step::Off { lane } => {
                let l = &course.lanes[lane];
                let over = rider.spot.s + ahead - l.len();
                let next = l.exits.first().map_or(course.pool, |e| course.lanes[e.lane].frame(0.0).pos);
                let end = l.frame(l.len()).pos;
                end + (next - end).normalize_or(Vec3::NEG_Z) * over
            }
        }
    }

    // `aspect` is width over height: tall screens need a wider view from further back to see the whole slide
    pub fn follow(&mut self, course: &Course, rider: &Rider, aspect: f32, time: f32, shake: &Shake, dt: f32) -> View {
        let tall = (TALL * (WIDE / aspect).powf(0.3)).min(TALLEST);
        let back = (ACROSS / (2.0 * tall * aspect)).max(NEAREST);
        let narrow = ((1.0 - aspect) * 2.0).clamp(0.0, 1.0);
        let high = mix(HIGH, HIGHEST, narrow);
        let rush = rider.vel.length() - super::rider::CRUISE;
        // Round a loop the rider's own way turns over, so it goes by the loop's
        let own = course.loops.iter().find(|l| rider.spot.lane == l.lane && (l.from..l.to()).contains(&rider.spot.s));
        let (along, bend) = own.map_or((rider.along, rider.bend), |l| (l.ahead, 0.0));
        let ahead = flat(along);
        let level = |v: Vec3| Vec3::new(v.x, 0.0, v.z);

        let moved = rider.pos - self.last;
        self.last = rider.pos;
        let (carried, target) = match rider.mode {
            Mode::Slide => {
                let f = course.frame(rider.spot);
                (moved.project_onto_normalized(rider.along), f.pos + f.right * rider.spot.x * mix(FOLLOW, FOLLOW_NARROW, narrow) + f.up * super::BALL)
            }
            Mode::Rim => {
                let f = course.frame(rider.spot);
                let over = (rider.pos - rider.ground).dot(f.up);
                (moved.project_onto_normalized(rider.along), f.pos + f.right * rider.spot.x * mix(FOLLOW, FOLLOW_NARROW, narrow) + f.up * over * RISE)
            }
            Mode::Soar => (moved.project_onto_normalized(rider.along), rider.pos),
            Mode::Fly | Mode::Mat => (moved * Vec3::new(1.0, 0.7, 1.0), rider.pos),
            Mode::Pool => (moved * Vec3::new(1.0, 0.0, 1.0), Vec3::new(rider.pos.x, course.pool.y + 0.5, rider.pos.z)),
            Mode::Fall => (moved * Vec3::new(0.4, 0.9, 0.4), rider.pos),
            Mode::Floor => (Vec3::ZERO, rider.ground),
        };

        let swing = match (&course.hole, rider.mode) {
            (Some(hole), Mode::Fall) => ramp(SWING[0], SWING[1], rider.pos.y - hole.floor()),
            (_, Mode::Floor) => 1.0,
            _ => 0.0,
        };
        let (offset, look) = match rider.mode {
            Mode::Slide | Mode::Rim | Mode::Soar => {
                let far = back * (1.0 + (rush * RUSH).clamp(-0.12, 0.12)) * if rider.mode == Mode::Soar { SOAR_BACK } else { 1.0 };
                let slope = along.y.clamp(-0.6, 0.1);
                let road = if own.is_some() { ahead } else { level(Self::road(course, rider) - target).normalize_or(ahead) };
                // Back along the bend, not straight back over its rim
                let inside = level(along.cross(Vec3::Y)) * bend.clamp(-0.03, 0.03) * far * far * 0.5;
                let offset = (ahead + Vec3::Y * slope).normalize() * -far + Vec3::Y * far * high + inside;
                let look = level(-offset).normalize_or(ahead).lerp(road, mix(GLANCE, GLANCE_NARROW, narrow)).normalize_or(ahead);
                (offset, look + Vec3::Y * (slope * 0.8 - tall * HORIZON))
            }
            Mode::Fly | Mode::Mat => {
                let aside = rider.across * back * 0.28 * if rider.twist < 0.0 { -1.0 } else { 1.0 };
                let offset = ahead * -back * mix(1.15, 1.0, narrow) + Vec3::Y * back * 0.55 + aside;
                (offset, (Self::road(course, rider) - rider.pos) * mix(0.35, 0.1, narrow) - offset)
            }
            Mode::Pool => {
                self.orbit += mix(ORBIT_FAST, ORBIT, ramp(ORBIT_FACE * 0.4, ORBIT_FACE, self.orbit)) * dt;
                let around = Quat::from_rotation_y(self.orbit) * -ahead;
                let out = level(target - course.pool);
                let offset = (out + around * POOL_BACK).clamp_length_max(POOL_CLEAR) - out + Vec3::Y * POOL_HIGH;
                (offset, Vec3::Y * 0.5 - offset)
            }
            Mode::Fall => {
                let offset = ahead * -FALL_BACK + Vec3::Y * FALL_HIGH;
                course.hole.as_ref().map_or((offset, -offset), |h| {
                    let (eye, cave) = cave(h, rider, narrow);
                    let to = h.inside((rider.pos + offset).lerp(eye, swing), FALL_CLEAR);
                    let seen = (rider.pos - Vec3::Y * FALL_LOOK).lerp(eye + cave, swing);
                    (to - rider.pos, seen - to)
                })
            }
            Mode::Floor => {
                let (eye, look) = course.hole.as_ref().map_or((target, ahead), |h| cave(h, rider, narrow));
                (eye - target, look)
            }
        };
        let look = look.normalize_or(ahead);

        if self.fresh {
            self.fresh = false;
            (self.anchor, self.offset, self.look) = (SpringVec3::at(target), SpringVec3::at(offset), SpringVec3::at(look));
            self.fov = Spring::at(tall);
        }
        self.anchor.value += carried;
        self.anchor.step(target, ANCHOR, dt);
        let hurry = HURRY.map(|h| mix(1.0, h, swing) * dt);
        self.offset.step(offset, OFFSET, hurry[0]);
        self.look.step(look, LOOK, hurry[1]);
        if self.was == Mode::Fly && rider.mode == Mode::Slide {
            self.thump.kick(-0.3 - 0.4 * rider.impact, THUMP);
        }
        if matches!(self.was, Mode::Rim | Mode::Soar) && rider.mode == Mode::Slide {
            self.thump.kick(-0.3 * rider.impact, THUMP);
        }
        self.was = rider.mode;
        let thump = self.thump.step(0.0, THUMP, dt);
        let tall = self.fov.step(tall * (1.0 + WIDEN * shake.rush()), ZOOM, dt);
        let turn = (bend * rider.speed * rider.speed * 0.005).clamp(-ROLL, ROLL);
        let roll = self.roll.step(turn, TILT, dt);

        let round = self.swoop.step(0.0, SWOOP, dt);
        let front = ramp(0.0, SWOOP_FROM, round);
        let around = Quat::from_rotation_y(round);
        let mut from = around * self.offset.value * mix(1.0, 0.62, front);
        from.y = from.y.max(3.2 * front);
        let eye = self.anchor.value + from + Vec3::Y * thump;
        let eye = match &course.hole {
            Some(hole) if rider.mode.past() => {
                let off = hole.inside(eye, FALL_CLEAR) - rider.pos;
                hole.inside(rider.pos + off.normalize_or(Vec3::Y) * off.length().max(FALL_NEAR), FALL_CLEAR)
            }
            _ => eye,
        };
        let look = (around * self.look.value).lerp((-from).normalize_or(ahead), front);
        let duck = duck(course, rider, eye);
        let (eye, look) = (eye + duck, look - duck * 0.8 / from.length().max(1.0));

        let look = if rider.mode.past() && course.hole.is_some() {
            let to = (rider.pos - eye).normalize_or(look);
            let off = look.angle_between(to);
            let most = SIGHT * (tall * aspect.min(1.0)).atan();
            Quat::IDENTITY.slerp(Quat::from_rotation_arc(look.normalize_or(to), to), (1.0 - most / off.max(most)).max(0.0)) * look
        } else {
            look
        };

        self.span = 2.0 * from.length() * tall * aspect.min(1.0);
        let focus = rider.pos + ahead * 10.0;
        // Both keep count of the rider, and no loop is near a trampoline
        let sights = (self.round.follow(course, rider, narrow, shake.off, dt), self.over.follow(course, rider, narrow, shake.off, dt));
        let (eye, look, tall, focus) = match sights.0.or(sights.1) {
            Some(sight) => {
                let (eye, to) = (eye.lerp(sight.eye, sight.share), (sight.target - sight.eye).normalize_or(ahead));
                (eye, look.lerp(to, sight.share), tall + mix(ROUND[0], ROUND[1], narrow) * sight.share, focus.lerp(sight.middle, sight.share))
            }
            None => (eye, look, tall, focus),
        };
        let fov = 2.0 * tall.atan();
        let mut view = aim(eye, eye + look, fov, focus, time, shake);
        view.up = Quat::from_axis_angle((view.target - view.eye).normalize_or(Vec3::NEG_Z), roll) * view.up;
        view
    }
}

// Where the eye goes at the bottom of the hole and the way it looks, with the heap in front of the restaurant
fn cave(hole: &Hole, rider: &Rider, narrow: f32) -> (Vec3, Vec3) {
    let [back, high] = [CAVE_BACK, CAVE_HIGH].map(|[wide, tall]| mix(wide, tall, narrow));
    let eye = Vec3::new(CAVE_DRIFT * wave(rider.fall.down * 0.09), high - DEPTH, back);
    (hole.world(eye), hole.turn * (CAVE_LOOK - Vec3::Y * DEPTH - eye))
}

pub fn aim(eye: Vec3, target: Vec3, fov: f32, focus: Vec3, time: f32, shake: &Shake) -> View {
    let forward = (target - eye).normalize_or(Vec3::NEG_Z);
    let right = forward.cross(Vec3::Y).normalize_or(Vec3::X);
    let turn = shake.turn();
    let turned = Quat::from_axis_angle(right, turn.x) * Quat::from_axis_angle(Vec3::Y, turn.y) * forward;
    View { eye, target: eye + turned, up: Quat::from_axis_angle(turned, turn.z) * Vec3::Y, fov, focus, time }
}
