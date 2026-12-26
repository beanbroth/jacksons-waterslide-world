use super::bounce::Press;
use super::fall::Fall;
use super::rim::Rim;
use super::soar::Soar;
use super::{Flight, Input, Swivel};
use crate::core::{Spring, SpringVec3, Tune, mix, ramp, wave};
use crate::course::{Course, Frame, Spot, Step};
use crate::events::Event;
use crate::fx::Fx;
use glam::{Affine3A, Mat3, Quat, Vec3};

pub const BALL: f32 = 0.45;
// Along the lane: `PULL` is how fast speed settles, and CRUISE is held on a slope whose sine is CRUISE_SLOPE
pub const CRUISE: f32 = 26.0;
const PULL: f32 = 70.0;
// Shares of that on dry plastic and in the stream, how much sooner the stream has a rider up to speed, and how fast it
// takes a rider along sideways
const DRY: f32 = 0.88;
const WET: f32 = 1.08;
const HURRY: f32 = 1.8;
const CARRY: f32 = 2.5;
const CRUISE_SLOPE: f32 = 0.13;
const STEEPEST: f32 = 0.25;
const SLOWEST: f32 = 14.0;
const GET_GOING: f32 = 5.0;
// Ramps are climbed as if the last of the slope went on
const RAMP: f32 = 34.0;
const RAMP_SLOPE: f32 = 0.12;
// Round a loop: a rider's speed half way up and at the top, and how firmly it is kept there
const ROUND: [f32; 2] = [29.0, 24.0];
const HASTE: f32 = 3.0;
const ROUND_PACE: f32 = 0.9;
// Metres before a loop when the page is told of it
const LOOP_CALL: f32 = 14.0;
// A booster gives at least the first of these, and each one after it so much more, up to the last
const BOOST: f32 = 40.0;
const BOOST_MORE: f32 = 7.0;
const TOP: f32 = 58.0;
// Half a booster pad's length and width, and a little grace across
const PAD: [f32; 2] = [2.2, 1.8];
// What a whole row of stars is worth, up to a booster's speed
const SPUR: f32 = 7.0;
// Across it
const GRAVITY: f32 = 22.0;
const STEER: f32 = 19.0;
const GRIP: f32 = 20.0;
const GLIDE: f32 = 3.5;
const RIM: f32 = 16.0;
const DIVIDER: f32 = 0.12;
const DIVIDER_NEAR: f32 = 1.4;
const DIVIDER_SHOVE: f32 = 30.0;
// A finger moves the rider itself, not its speed
const FOLLOW: f32 = 28.0;
const FOLLOW_MOST: f32 = 32.0;
const FOLLOW_AIR: f32 = 14.0;
// Seconds the rider keeps its grip after the hand lets go, so it stops where it was put
const KEY_HOLD: f32 = 0.15;
const FINGER_HOLD: f32 = 0.3;
// Hops over rollers
const HOP_MOST: f32 = 1.4;
const BOUNCE: f32 = 0.16;
const BOUNCE_MOST: f32 = 2.6;
const LOOK: f32 = 1.5;
// A seat that jumps this far beyond its speed is a seam in the course and is smoothed over. Long steps are allowed more
const SEAM: f32 = 0.08;
const SEAM_RATE: f32 = 3.0;
const SMOOTH: Tune = Tune::new(1.6, 1.0);
const FACE: Tune = Tune::new(3.6, 0.7);
const LEAN: Tune = Tune::new(4.0, 0.85);
const LOST: f32 = 4.0;
// The pool
const BOB: Tune = Tune::new(0.65, 0.22);
const WADE: f32 = 1.3;
const POOL_ROOM: f32 = 9.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Slide,
    Fly,
    Pool,
    // Up over the edge of the slide and back
    Rim,
    // On wings, high over the slide
    Soar,
    // Down the rocky hole
    Fall,
    // On the ground at the bottom of it
    Floor,
    // Down in the giant trampoline
    Mat,
}

impl Mode {
    // Off the end of the slide for good
    pub fn past(self) -> bool {
        matches!(self, Self::Pool | Self::Fall | Self::Floor)
    }
}

// A sphere sliding in the trough: `s` along and `x` across the lane while it is on the slide, a guided body off a ramp
pub struct Rider {
    pub spot: Spot,
    pub speed: f32,
    pub drift: f32,
    pub pos: Vec3,
    pub vel: Vec3,
    pub mode: Mode,
    pub steer: f32,
    pub up: Vec3,
    // The surface point under it, which rises with it over a hop on the slide
    pub ground: Vec3,
    // The lane's direction under it, or the way it flies
    pub along: Vec3,
    pub across: Vec3,
    // Turn of the lane to the right, radians a metre
    pub bend: f32,
    // 1 is the player's cruise
    pub pace: f32,
    // Which way it likes to roll in the air, -1 to 1
    pub twist: f32,
    // The player's moments are told to the page and shake the view
    pub player: bool,
    // How hard the last landing was, 0 to 1
    pub impact: f32,
    // Knocks since the puppet last took them
    pub knock: Vec3,
    // How far into the stream it is, 0 to 1
    pub wet: f32,
    // Share of the flight on wings still left, 0 when not flying
    pub soar: f32,
    pub flight: Option<Flight>,
    pub rim: Option<Rim>,
    pub fall: Fall,
    pub press: Press,
    pub wings: Option<Soar>,
    pub(super) rim_rest: f32,
    lift: f32,
    rise: f32,
    pull: f32,
    hold: f32,
    pub(super) seam: SpringVec3,
    pub(super) face: Swivel,
    lean: Spring,
    // The booster pad it is on
    pad: Option<usize>,
    bob: Spring,
    clock: f32,
    // The fork already told to the page
    told: usize,
}

pub(super) struct Seat {
    pub ground: Vec3,
    pub up: Vec3,
    pub across: Vec3,
}

// A ball rests on two points either side of its middle, so creases in the slide are rolled over smoothly
pub(super) fn seat(f: &Frame, x: f32) -> Seat {
    let across = (f.point(x + BALL) - f.point(x - BALL)).normalize_or(f.right);
    Seat { ground: f.point(x), up: across.cross(f.tangent).normalize_or(f.up), across }
}

// How far across the rider may be. A risen divider walls it into its own trough
pub(super) fn walls(f: &Frame, x: f32) -> (f32, f32) {
    let edge = (f.half_width() - BALL).max(0.1);
    if f.lanes < 2 || f.ridge <= DIVIDER {
        return (-edge, edge);
    }
    let lane = (((x + f.half_width()) / f.lane_width()) as usize).min(f.lanes as usize - 1);
    let half = f.lane_width() * 0.5 - BALL * ramp(DIVIDER, 0.7, f.ridge);
    let middle = f.lane_center(lane);
    ((middle - half).max(-edge), (middle + half).min(edge))
}

impl Rider {
    pub fn new(course: &Course, spot: Spot) -> Self {
        let f = course.frame(spot);
        let seat = seat(&f, spot.x);
        let mut rider = Self {
            spot,
            speed: 0.0,
            drift: 0.0,
            pos: seat.ground + seat.up * BALL,
            vel: Vec3::ZERO,
            mode: Mode::Slide,
            steer: 0.0,
            up: seat.up,
            ground: seat.ground,
            along: f.tangent,
            across: seat.across,
            bend: 0.0,
            pace: 1.0,
            twist: 0.0,
            player: false,
            impact: 0.0,
            knock: Vec3::ZERO,
            wet: course.lanes[spot.lane].wet(spot.s, spot.x),
            soar: 0.0,
            flight: None,
            rim: None,
            fall: Fall::default(),
            press: Press::default(),
            wings: None,
            rim_rest: 0.0,
            lift: 0.0,
            rise: 0.0,
            pull: 0.0,
            hold: 0.0,
            seam: SpringVec3::default(),
            face: Swivel::at(Quat::IDENTITY),
            lean: Spring::default(),
            pad: None,
            bob: Spring::default(),
            clock: 0.0,
            told: usize::MAX,
        };
        rider.face = Swivel::at(rider.heading());
        rider
    }

    // `input.drag` is in metres
    pub fn step(&mut self, course: &Course, input: Input, dt: f32, fx: &mut Fx) {
        if dt <= 0.0 {
            return;
        }
        self.clock += dt;
        self.hold = (self.hold - dt).max(if input.drag != 0.0 { FINGER_HOLD } else { KEY_HOLD * input.axis.abs() });
        self.pull += input.drag;
        let most = if self.mode == Mode::Slide { FOLLOW_MOST } else { FOLLOW_AIR } * dt;
        let pulled = (self.pull * (1.0 - (-FOLLOW * dt).exp())).clamp(-most, most);
        self.pull -= pulled;
        match self.mode {
            Mode::Slide => self.slide(course, input.axis, pulled, dt, fx),
            Mode::Fly => self.fly(course, input.axis, pulled, dt, fx),
            Mode::Pool => self.bathe(course, dt),
            Mode::Rim => self.over_rim(course, dt, fx),
            Mode::Fall => self.plunge(course, input.axis, pulled, dt, fx),
            Mode::Floor => self.groan(course, dt),
            Mode::Soar => self.soaring(course, input.axis, pulled, dt, fx),
            Mode::Mat => self.stretch(course, input.axis, pulled, dt, fx),
        }
        self.steer = self.lean.step((input.axis + pulled / dt / STEER).clamp(-1.0, 1.0), LEAN, dt);
        if self.mode == Mode::Floor {
            let facing = course.hole.as_ref().map_or(self.face.turn, |h| self.fall.facing(h));
            self.face.step(facing, FACE, dt);
        } else if self.mode != Mode::Fall {
            self.face.step(self.heading(), FACE, dt);
        }
    }

    fn slide(&mut self, course: &Course, axis: f32, pulled: f32, dt: f32, fx: &mut Fx) {
        let lane = &course.lanes[self.spot.lane];
        let f = lane.frame(self.spot.s);
        let (back, front) = ((self.spot.s - LOOK).max(0.0), (self.spot.s + LOOK).min(lane.len()));
        let (before, after) = (lane.frame(back), lane.frame(front));
        self.bend = (after.tangent - before.tangent).dot(f.right) / (front - back).max(0.5);
        let here = seat(&f, self.spot.x);
        let lean = here.across.dot(f.right).max(0.2);
        // The line this side of the slide takes as it banks and narrows. A narrowing wall carries a rider on it along
        let slip = self.spot.x.signum() * (1.0 - lean * lean);
        let line = |g: &Frame| g.point(self.spot.x + slip * (g.flat - f.flat));
        let (ahead, behind) = ((front - self.spot.s).max(0.01), (self.spot.s - back).max(0.01));
        let to = if ahead > 0.1 { (line(&after) - here.ground) / ahead } else { f.tangent };
        let from = if behind > 0.1 { (here.ground - line(&before)) / behind } else { to };
        let track = (to + from) * 0.5;
        let crest = (from - to).dot(here.up) / ((ahead + behind) * 0.5).max(0.5);

        let least = if lane.jump && lane.len() - self.spot.s < RAMP { RAMP_SLOPE } else { CRUISE_SLOPE * (SLOWEST / CRUISE).powi(2) };
        let slope = (-f.tangent.y).clamp(least, STEEPEST);
        self.wet = lane.wet(self.spot.s, self.spot.x);
        let share = self.speed / (CRUISE * self.pace * mix(DRY, WET, self.wet));
        // Round a loop the slide's floor is down and nobody is ever too slow
        let round = course.looping(self.spot.lane, self.spot.s);
        let sky = Vec3::Y.lerp(f.up, round).normalize_or(f.up);
        self.speed += PULL * mix(1.0, HURRY, self.wet) * (slope - CRUISE_SLOPE * share * share) * (1.0 - round) * dt;
        self.speed += (mix(ROUND[0], ROUND[1], -f.up.y) * self.pace.max(ROUND_PACE) - self.speed) * HASTE * round * dt;
        self.speed += (SLOWEST * self.pace - self.speed).max(0.0) * GET_GOING * dt;
        self.boost(course, fx);

        let fling = -self.speed * self.speed * self.bend * here.across.dot(f.right) * (1.0 - round);
        self.drift += (fling - GRAVITY * here.across.dot(sky)) * dt;
        if f.lanes > 1 && f.ridge > 0.0 {
            let width = f.lane_width();
            let line = ((self.spot.x + f.half_width()) / width).round().clamp(1.0, f.lanes as f32 - 1.0) * width - f.half_width();
            let off = self.spot.x - line;
            let near = (1.0 - off.abs() / DIVIDER_NEAR).max(0.0) * (f.ridge * 4.0).min(1.0);
            self.drift += DIVIDER_SHOVE * near * off.signum() * dt;
        }
        let grip = if self.hold > 0.0 {
            GRIP
        } else {
            let stream = (lane.stream(front).x - lane.stream(back).x) / (front - back).max(0.5) * self.speed;
            self.drift += (stream - self.drift) * CARRY * self.wet * dt;
            GLIDE
        };
        self.drift = axis * STEER + (self.drift - axis * STEER) * (-grip * dt).exp();

        let (low, high) = walls(&f, self.spot.x);
        let clear = self.clears(course, &f, self.drift + pulled / dt);
        if clear.is_none() {
            self.drift = self.drift.min(((high - self.spot.x) * RIM).max(0.0)).max(((low - self.spot.x) * RIM).min(0.0));
        }
        let climb = self.drift.abs() + pulled.abs() / dt;
        let by = self.speed * dt / track.length().clamp(0.7, 1.5);
        let x = self.spot.x + (self.drift * dt + pulled) * lean + slip * (after.flat - before.flat) / (ahead + behind) * by;
        let held = x.clamp(low.min(high), high.max(low));
        // Up a curved wall the ball goes round a smaller circle than the surface under it
        let inner = if lean < 0.999 { (1.0 - (BALL + self.lift) / f.radius).max(0.0) } else { 1.0 };
        let mut side = here.across * (self.drift + pulled / dt) * inner;
        if held != x {
            self.pull = 0.0;
            // Going over the rim it keeps its climb
            if clear.is_none() {
                self.drift = (held - self.spot.x) / dt;
                side = f.right * self.drift * inner;
            }
        }
        self.rim_rest -= dt;
        self.spot.x = held;
        let vel = track / dt * by + side;

        let press = GRAVITY * here.up.dot(sky) - self.speed * self.speed * crest;
        if self.lift > 0.0 || self.rise > 0.0 || press < 0.0 {
            self.rise -= press * dt;
            self.lift = (self.lift + self.rise * dt).min(HOP_MOST);
            if self.lift <= 0.0 {
                if self.rise < -4.0 {
                    fx.crown(course, self.spot, self.speed, self.drift, 0.2 * self.wet);
                }
                (self.lift, self.rise) = (0.0, 0.0);
            }
        }

        match course.advance(self.spot, by) {
            Step::On(spot) => {
                if self.player {
                    self.tell_road(course, spot, fx);
                }
                self.spot = spot;
                self.settle(course, vel, dt);
                if let Some(side) = clear {
                    self.leap(course, side, climb, held != x, fx);
                }
            }
            Step::Off { lane: end } => {
                self.spot = Spot { lane: end, s: course.lanes[end].len(), x: self.spot.x };
                self.settle(course, vel, dt);
                self.take_off(course, end, self.along * self.speed, side.dot(self.across), fx);
            }
        }
    }

    // Off the end of a lane. `sway` is its speed across and `vel` the rest of it
    pub(super) fn take_off(&mut self, course: &Course, end: usize, vel: Vec3, sway: f32, fx: &mut Fx) {
        let twist = (self.steer + sway / STEER + self.twist).clamp(-1.0, 1.0);
        self.flight = Some(match course.bounce_after(end) {
            Some(bounce) => self.to_mat(course, bounce, vel, sway * 0.5, twist),
            None => Flight::launch(course, end, self.spot.x, self.pos, vel, sway * 0.5, twist),
        });
        self.mode = Mode::Fly;
        // The flight starts from where the seam left the body
        self.seam = SpringVec3::default();
        (self.lift, self.rise) = (0.0, 0.0);
        // Fx makes the player's own water from its moves
        if self.player {
            fx.say(Event::Fly, self.pos, self.speed, 0.0, 0.0);
        } else {
            fx.spray(self.ground, self.vel, Vec3::Y * 2.0, 0.6 * self.wet);
        }
    }

    fn boost(&mut self, course: &Course, fx: &mut Fx) {
        let s = self.spot;
        let on = |b: &Spot| b.lane == s.lane && (b.s - s.s).abs() < PAD[0] && (b.x - s.x).abs() < PAD[1];
        let pad = course.boosts.iter().position(on);
        if pad.is_some() && pad != self.pad {
            let pace = self.pace.clamp(0.7, 1.0);
            self.speed = (self.speed + BOOST_MORE).clamp(BOOST * pace, TOP * pace);
            if self.player {
                fx.say(Event::Boost, self.pos, 0.0, 0.0, 0.0);
            }
        }
        self.pad = pad;
    }

    // A little faster for a second or so. In the air it is felt from the landing on
    pub fn spur(&mut self) {
        self.speed = self.speed.max((self.speed + SPUR).min(BOOST));
    }

    // Tells the page of forks and loops on the way to `spot`
    pub(super) fn tell_road(&mut self, course: &Course, spot: Spot, fx: &mut Fx) {
        let lane = &course.lanes[spot.lane];
        let near = |s: f32| course.loops.iter().position(|l| l.lane == spot.lane && (l.from - LOOP_CALL..l.from).contains(&s));
        if let Some(i) = near(spot.s).filter(|_| spot.lane == self.spot.lane && near(self.spot.s).is_none()) {
            fx.say(Event::Loop, self.pos, i as f32, 0.0, 0.0);
        }
        if lane.exits.len() > 1 && self.told != spot.lane && (lane.len() - spot.s) < self.speed * 2.5 {
            self.told = spot.lane;
            fx.say(Event::Fork, self.pos, lane.exits.len() as f32, 0.0, 0.0);
        }
        if spot.lane != self.spot.lane && course.lanes[self.spot.lane].exits.len() > 1 {
            fx.say(Event::Path, self.pos, lane.flavor as u32 as f32, 0.0, 0.0);
        }
    }

    // Seats the ball on the lane. `vel` is its velocity over the surface, and any jump beyond that is smoothed over
    fn settle(&mut self, course: &Course, vel: Vec3, dt: f32) {
        let f = course.frame(self.spot);
        let seat = seat(&f, self.spot.x);
        (self.up, self.across, self.along) = (seat.up, seat.across, f.tangent);
        self.vel = vel + seat.up * self.rise;
        let at = seat.ground + seat.up * (BALL + self.lift);
        let jump = self.pos + self.vel * dt - (at + self.seam.value);
        if jump.length() > SEAM + SEAM_RATE * dt {
            self.seam.value += jump;
        }
        self.pos = at + self.settling(dt);
        self.ground = self.pos - self.up * BALL;
    }

    // What is left of the last seam, on its way out
    pub(super) fn settling(&mut self, dt: f32) -> Vec3 {
        self.seam.step(Vec3::ZERO, SMOOTH, dt)
    }

    fn fly(&mut self, course: &Course, axis: f32, pulled: f32, dt: f32, fx: &mut Fx) {
        let Some(mut flight) = self.flight else { return self.mode = Mode::Slide };
        self.wet = 0.0;
        let last = self.pos;
        self.pos = flight.step(axis, pulled, dt) + self.settling(dt);
        self.vel = (self.pos - last) / dt;
        self.along = flight.heading();
        self.across = flight.right();
        self.bend = 0.0;
        self.drift = flight.side_speed;
        let Some(lane) = flight.lane else {
            self.flight = Some(flight);
            if let Some(bounce) = course.bounce_after(self.spot.lane) {
                return self.over_mat(course, bounce, fx);
            }
            self.ground = Vec3::new(self.pos.x, course.pool.y, self.pos.z);
            self.up = Vec3::Y;
            if self.pos.y < course.pool.y + BALL || flight.time > flight.length + LOST {
                match &course.hole {
                    Some(hole) => self.drop_in(hole),
                    None => self.splash(course, fx),
                }
            }
            return;
        };
        let (spot, height) = course.over(lane, self.pos, flight.hint);
        flight.hint = spot.s;
        self.flight = Some(flight);
        let f = course.lanes[lane].frame(spot.s);
        let edge = (f.half_width() - BALL).max(0.1);
        let under = seat(&f, spot.x.clamp(-edge, edge));
        (self.ground, self.up) = (under.ground, under.up);
        let falling = self.vel.dot(under.up) < 0.0;
        // Heights are only true between the rims, and the flight is planned to be there by its end
        let inside = spot.s >= 0.0 && (spot.x.abs() < f.half_width() || flight.time > flight.length);
        if (height < BALL && inside && falling && flight.time > flight.length * 0.4) || flight.time > LOST {
            self.land(course, Spot { s: spot.s.max(0.0), x: spot.x.clamp(-edge, edge), ..spot }, 1.0, fx);
        }
    }

    // `weight` is how much of the fall is felt
    pub(super) fn land(&mut self, course: &Course, spot: Spot, weight: f32, fx: &mut Fx) {
        let f = course.frame(spot);
        let seat = seat(&f, spot.x);
        let fall = -self.vel.dot(seat.up) * weight;
        self.impact = (fall / 14.0).clamp(0.15, 1.0);
        self.speed = self.vel.dot(f.tangent).max(self.speed * 0.95).clamp(SLOWEST * self.pace, TOP);
        self.drift = self.vel.dot(seat.across) * 0.5;
        (self.lift, self.rise) = (0.0, (fall * BOUNCE).clamp(0.0, BOUNCE_MOST));
        self.spot = spot;
        self.wet = course.lanes[spot.lane].wet(spot.s, spot.x);
        self.mode = Mode::Slide;
        self.flight = None;
        self.seam = SpringVec3 { value: self.pos - (seat.ground + seat.up * BALL), speed: Vec3::ZERO };
        self.vel = f.tangent * self.speed + seat.across * self.drift;
        (self.up, self.across, self.along, self.ground) = (seat.up, seat.across, f.tangent, self.pos - seat.up * BALL);
        if self.player {
            fx.say(Event::Land, self.pos, self.impact, 0.0, 0.0);
            fx.shake.add((0.2 + 0.4 * self.impact) * weight);
        } else {
            fx.crown(course, spot, self.speed, self.drift, 0.4 * self.wet);
        }
    }

    fn splash(&mut self, course: &Course, fx: &mut Fx) {
        self.mode = Mode::Pool;
        self.flight = None;
        self.wet = 1.0;
        self.impact = (-self.vel.y / 20.0).clamp(0.3, 1.0);
        self.bob = Spring { value: self.pos.y - course.pool.y, speed: self.vel.y * 0.45 };
        if self.player {
            fx.say(Event::Splash, self.pos, self.impact, 0.0, 0.0);
        } else {
            fx.splash(self.ground.with_y(0.0), Vec3::Y, 1.0);
        }
    }

    fn bathe(&mut self, course: &Course, dt: f32) {
        let middle = Vec3::new(course.pool.x - self.pos.x, 0.0, course.pool.z - self.pos.z);
        let mut flow = Vec3::new(self.vel.x, 0.0, self.vel.z) * (-WADE * dt).exp();
        flow += (middle - middle.clamp_length_max(POOL_ROOM)) * dt;
        flow += Vec3::new(wave(self.clock * 0.11 + self.twist), 0.0, wave(self.clock * 0.07 + 0.3)) * 0.4 * dt;
        let swell = 0.07 * wave(self.clock * 0.45 + self.twist);
        self.bob.step(swell, BOB, dt);
        self.vel = flow + Vec3::Y * self.bob.speed;
        self.pos = Vec3::new(self.pos.x, course.pool.y, self.pos.z) + flow * dt + Vec3::Y * self.bob.value;
        self.ground = Vec3::new(self.pos.x, course.pool.y, self.pos.z);
        (self.up, self.drift, self.speed) = (Vec3::Y, 0.0, flow.length());
    }

    // A shove from another rider, in metres a second
    pub fn shove(&mut self, by: Vec3) {
        match (self.mode, &mut self.flight) {
            (Mode::Fly, Some(flight)) => flight.side_speed += by.dot(self.across),
            (Mode::Pool, _) => self.vel += Vec3::new(by.x, 0.0, by.z),
            (Mode::Fall | Mode::Floor, _) => {}
            _ => {
                self.drift += by.dot(self.across);
                self.speed = (self.speed + by.dot(self.along)).max(0.0);
            }
        }
    }

    // Thrown off the surface, in metres a second
    pub fn toss(&mut self, up: f32) {
        if self.mode == Mode::Slide {
            self.rise = self.rise.max(up);
        }
    }

    fn heading(&self) -> Quat {
        if self.mode == Mode::Pool {
            let forward = Vec3::new(self.along.x, 0.0, self.along.z).normalize_or(Vec3::NEG_Z);
            return Quat::from_mat3(&Mat3::from_cols(Vec3::Y.cross(forward), Vec3::Y, forward));
        }
        let yaw = (self.vel.dot(self.across) / self.speed.max(8.0)).atan().clamp(-0.6, 0.6);
        let (forward, up) = match &self.flight {
            Some(f) => ((self.along + Vec3::Y * mix(0.35, -0.3, f.share())).normalize(), Vec3::Y),
            None if self.mode == Mode::Rim => ((self.along + Vec3::Y * self.vel.y / self.speed.max(8.0) * 0.5).normalize(), self.up),
            None => (self.along, self.up),
        };
        let up = up.reject_from_normalized(forward).normalize_or(Vec3::Y);
        let base = Quat::from_mat3(&Mat3::from_cols(up.cross(forward), up, forward));
        // Turning right is about -y and leaning right about +z, as the body's right hand is at -x
        let body = base * Quat::from_rotation_y(-0.8 * yaw) * Quat::from_rotation_z(self.steer * 0.3);
        let body = self.rim.map_or(body, |r| body * r.trick(self.twist));
        self.flight.as_ref().map_or(body, |f| body * f.tumble())
    }

    // Middle of the body, +z the way it goes and y off the surface
    pub fn root(&self) -> Affine3A {
        Affine3A::from_rotation_translation(self.face.turn, self.pos)
    }

    // Course distance, which keeps counting through the air
    pub fn distance(&self, course: &Course) -> f32 {
        if let Some(at) = self.wings.as_ref().and_then(Soar::distance) {
            return at;
        }
        match (&self.flight, self.mode) {
            (Some(f), _) => mix(f.leave, f.land, f.share()),
            (_, Mode::Pool | Mode::Fall | Mode::Floor) => course.length,
            _ => course.distance(self.spot),
        }
    }

    pub fn progress(&self, course: &Course) -> f32 {
        self.distance(course) / course.length
    }
}

#[cfg(test)]
impl Rider {
    pub fn seam(&self) -> f32 {
        self.seam.value.length()
    }
}
