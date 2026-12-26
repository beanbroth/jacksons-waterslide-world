use super::bodies::{Bodies, Body, Feel, travel};
use super::toys::{BALLOON_SWAY, BITS, Burst, FLURRY, PIECES, Piece, SPOUT, TOYS, tints};
use crate::core::color::{STAR_GOLD, WHITE};
use crate::core::{Rgb, ramp, wave};
use crate::course::{Course, PropKind};
use crate::events::Event;
use crate::fx::{Fx, Look};
use crate::render::{Library, MeshId, Model, Queue};
use glam::{Affine3A, Mat3, Quat, Vec3};

// Metres round a rider's middle that knock things over
const RIDER: f32 = 0.65;
const REST: f32 = 0.18;
// Metres between two things that still counts as touching
const TOUCHING: f32 = 0.5;
// Seconds before a knock reaches the next thing in a stack
const RIPPLE: (f32, f32) = (0.03, 0.09);
const LASTS: (f32, f32) = (1.8, 3.2);
const BEHIND: f32 = 14.0;
// Metres to the side of the player inside which a thing it has passed would hide it from the camera
const IN_THE_WAY: f32 = 1.6;
const FAR: f32 = 170.0;
// Metres from the eye over which a loose thing shrinks, so it never blocks the view
const CLOSE: (f32, f32) = (1.5, 4.5);
// Metres from the player past which a smash makes no particles
const HEARD: f32 = 45.0;
// Most speed all the hits of one moment can take, and how much of that comes back a second
const MOST_TOLL: f32 = 0.12;
const TOLL_REST: f32 = 0.25;
const MOST_EVENTS: usize = 3;
const FULL_STACK: f32 = 9.0;
// A broken hydrant's water: how long it spouts, the drops a second and how fast they go up
const SPOUTS: usize = 4;
const SPOUT_LASTS: f32 = 2.5;
const SPOUT_RATE: f32 = 90.0;
const SPOUT_SPEED: f32 = 11.0;

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Asleep,
    // Knocked by a neighbour that is already moving, and about to follow it
    Waking { wait: f32, push: Vec3 },
    Gone,
}

// A thing standing in its stack
struct Prop {
    kind: PropKind,
    mesh: MeshId,
    middle: Vec3,
    // Height of its middle over its base
    stands: f32,
    turn: Quat,
    up: Vec3,
    scale: f32,
    lane: usize,
    s: f32,
    tints: [Rgb; 2],
    stack: usize,
    state: State,
}

impl Prop {
    // The larger of how wide and how tall it is from its middle. A balloon's string does not count
    fn half(&self) -> f32 {
        TOYS[self.kind as usize].feel.radius.max(self.stands.min(0.6)) * self.scale
    }
}

struct Spout {
    at: Vec3,
    up: Vec3,
    left: f32,
}

struct Stack {
    size: usize,
    struck: bool,
}

// A rider going through things this step
struct Rider {
    pos: Vec3,
    vel: Vec3,
    // How far it came to get here
    came: f32,
    player: bool,
    near: bool,
}

// The hits of one step, told as one moment
#[derive(Default)]
struct Moment {
    kinds: [f32; PropKind::COUNT as usize],
    strongest: f32,
    at: Vec3,
}

pub struct Smash {
    // By PropKind, then by look
    whole: Vec<Vec<Model>>,
    pieces: Vec<MeshId>,
    props: Vec<Prop>,
    // Pairs that touch
    links: Vec<(u16, u16)>,
    stacks: Vec<Stack>,
    bodies: Bodies,
    spouts: Vec<Spout>,
    toll: f32,
    clock: f32,
}

impl Smash {
    pub fn new(library: &Library) -> Self {
        Self {
            whole: TOYS.iter().map(|t| t.models.iter().map(|m| library.get(m)).collect()).collect(),
            pieces: PIECES.iter().map(|p| library.get(p.0).mesh).collect(),
            props: Vec::new(),
            links: Vec::new(),
            stacks: Vec::new(),
            bodies: Bodies::new(),
            spouts: Vec::with_capacity(SPOUTS),
            toll: 0.0,
            clock: 0.0,
        }
    }

    pub fn reset(&mut self, course: &Course) {
        self.bodies.live.clear();
        self.spouts.clear();
        self.toll = 0.0;
        self.props = course
            .props
            .iter()
            .map(|p| {
                let f = course.frame(p.spot);
                let looks = &self.whole[p.kind as usize];
                let model = looks[p.look % looks.len()];
                let stands = -model.low.y;
                let up = f.normal(p.spot.x);
                // Faces the riders coming at it. `yaw` is a heading in the world, the slide's own plus a little
                let out = (-f.tangent).reject_from_normalized(up).normalize_or(Vec3::Z);
                let stand = Quat::from_mat3(&Mat3::from_cols(up.cross(out), up, out));
                Prop {
                    kind: p.kind,
                    mesh: model.mesh,
                    middle: p.pos + up * stands * p.scale,
                    stands,
                    turn: stand * Quat::from_rotation_y(p.yaw - f.tangent.x.atan2(f.tangent.z)),
                    up,
                    scale: p.scale,
                    lane: p.spot.lane,
                    s: p.spot.s,
                    tints: tints(p.kind, p.look),
                    stack: 0,
                    state: State::Asleep,
                }
            })
            .collect();
        self.link();
    }

    // Finds what touches what, and numbers the stacks that makes
    fn link(&mut self) {
        let props = &mut self.props;
        self.links.clear();
        let mut stack: Vec<usize> = (0..props.len()).collect();
        for a in 0..props.len() {
            for b in a + 1..props.len() {
                let reach = props[a].half() + props[b].half() + TOUCHING;
                if props[a].middle.distance_squared(props[b].middle) < reach * reach {
                    self.links.push((a as u16, b as u16));
                    let (keep, drop) = (stack[a], stack[b]);
                    stack.iter_mut().filter(|s| **s == drop).for_each(|s| *s = keep);
                }
            }
        }
        self.stacks = (0..stack.len()).map(|i| Stack { size: stack.iter().filter(|s| **s == i).count(), struck: false }).collect();
        for (prop, stack) in props.iter_mut().zip(stack) {
            prop.stack = stack;
        }
    }

    // `bodies` are the riders' middles and velocities, the player first. Returns the share of speed the player keeps
    pub fn step(&mut self, course: &Course, bodies: &[(Vec3, Vec3)], dt: f32, fx: &mut Fx) -> f32 {
        let Some(&player) = bodies.first() else {
            return 1.0;
        };
        if dt <= 0.0 {
            return 1.0;
        }
        self.clock += dt;
        self.toll = (self.toll - TOLL_REST * dt).max(0.0);
        let mut keep = 1.0;
        let mut moment = Moment::default();
        self.wake(player, dt, fx);
        for (i, &(pos, vel)) in bodies.iter().enumerate() {
            let near = pos.distance_squared(player.0) < HEARD * HEARD;
            let rider = Rider { pos, vel, came: vel.length() * dt, player: i == 0, near };
            let taken = self.strike(&rider, fx, &mut moment);
            let taken = taken.min(MOST_TOLL - self.toll);
            self.toll += taken;
            keep *= 1.0 - taken;
        }
        self.bodies.step(dt, |body, dt| travel(body, course, dt));
        for spout in &mut self.spouts {
            let drops = SPOUT_RATE * dt * (spout.left / SPOUT_LASTS) + fx.rng.unit();
            for _ in 0..drops as usize {
                let vel = spout.up * SPOUT_SPEED * fx.rng.range(0.75, 1.1) + fx.rng.ball() * 1.6;
                fx.particles.add(&SPOUT, spout.at, vel, &mut fx.rng);
            }
            spout.left -= dt;
        }
        self.spouts.retain(|s| s.left > 0.0);
        let ahead = player.1.normalize_or(Vec3::ZERO);
        for body in &mut self.bodies.live {
            if !body.fading() && body.pos.y < course.pool.y {
                fx.splash(body.pos, Vec3::Y, 0.3 * body.scale);
                body.fade();
            }
            let off = body.pos - player.0;
            let along = off.dot(ahead);
            if along < -BEHIND {
                body.left = 0.0;
            } else if along < -1.0 && off.length_squared() - along * along < IN_THE_WAY * IN_THE_WAY {
                body.fade();
            }
        }
        self.tell(&moment, player.1, fx);
        keep
    }

    // Something loose that comes from elsewhere
    pub fn toss(&mut self, body: Body) {
        self.bodies.add(body);
    }

    // Takes away the loose things that have got somewhere
    pub fn taken(&mut self, there: impl Fn(&Body) -> bool) -> impl Iterator<Item = Body> {
        self.bodies.live.extract_if(.., move |b| there(b))
    }

    // Things whose neighbours have gone follow them a beat later
    fn wake(&mut self, player: (Vec3, Vec3), dt: f32, fx: &mut Fx) {
        for i in 0..self.props.len() {
            let State::Waking { wait, push } = self.props[i].state else {
                continue;
            };
            if wait > dt {
                self.props[i].state = State::Waking { wait: wait - dt, push };
                continue;
            }
            let near = self.props[i].middle.distance_squared(player.0) < HEARD * HEARD;
            let breaks = push.length() > 15.0 && fx.rng.chance(0.3);
            self.launch(i, push, breaks, near, fx);
        }
    }

    // One rider against everything near it. Returns the share of speed that costs
    fn strike(&mut self, rider: &Rider, fx: &mut Fx, moment: &mut Moment) -> f32 {
        let &Rider { pos, vel, .. } = rider;
        let mut cost = 0.0;
        let ahead = vel.normalize_or(Vec3::NEG_Z);
        for i in 0..self.props.len() {
            let prop = &self.props[i];
            if prop.state == State::Gone {
                continue;
            }
            // The nearest it came on its way here this frame
            let back = (pos - prop.middle).dot(ahead).clamp(0.0, rider.came);
            let off = prop.middle - (pos - ahead * back);
            let toy = &TOYS[prop.kind as usize];
            // Anywhere from its middle down to its base, so sliding under a balloon takes its string
            let below = off.dot(prop.up).clamp(0.0, prop.stands * prop.scale);
            let reach = toy.feel.radius * prop.scale + RIDER;
            if (off - prop.up * below).length_squared() > reach * reach {
                continue;
            }
            let (kind, at, stack) = (prop.kind, prop.middle, prop.stack);
            let out = off.reject_from(ahead).normalize_or(prop.up);
            let push = vel * fx.rng.range(0.88, 1.3) + out * fx.rng.range(2.0, 7.0);
            if rider.player {
                cost += TOYS[kind as usize].cost;
                let stack = &mut self.stacks[stack];
                let strength = if stack.struck { 0.3 } else { (0.3 + stack.size as f32 / FULL_STACK).min(1.0) };
                stack.struck = true;
                let told = &mut moment.kinds[kind as usize];
                *told = told.max(strength);
                if strength > moment.strongest {
                    moment.strongest = strength;
                    moment.at = at;
                }
            }
            self.launch(i, push, rider.player, rider.near, fx);
        }
        for i in 0..self.bodies.live.len() {
            let body = self.bodies.live[i];
            let off = body.pos - pos;
            let reach = body.radius() + RIDER;
            if body.rest > 0.0 || body.fading() || off.length_squared() > reach * reach {
                continue;
            }
            let normal = off.normalize_or(Vec3::Y);
            let closing = (body.vel - vel).dot(normal);
            if closing > -1.0 {
                continue;
            }
            let out = off.reject_from(ahead).normalize_or(Vec3::Y);
            let push = vel * fx.rng.range(1.0, 1.25) + out * fx.rng.range(2.0, 6.0) + Vec3::Y * fx.rng.range(2.0, 6.0);
            if let (true, Some(kind)) = (rider.player, body.whole) {
                moment.kinds[kind as usize] = moment.kinds[kind as usize].max(0.2);
                cost += TOYS[kind as usize].cost * 0.5;
                if self.shatter(kind, body, push, fx) {
                    self.bodies.live[i].left = 0.0;
                    continue;
                }
            }
            let body = &mut self.bodies.live[i];
            body.vel = push;
            body.spin = fx.rng.ball() * 16.0;
            body.rest = REST;
        }
        cost
    }

    // Sends a standing thing flying, whole or in pieces, and passes the knock on to whatever touches it
    fn launch(&mut self, i: usize, push: Vec3, breaks: bool, near: bool, fx: &mut Fx) {
        let prop = &mut self.props[i];
        prop.state = State::Gone;
        let toy = &TOYS[prop.kind as usize];
        let (kind, middle, up) = (prop.kind, prop.middle, prop.up);
        let vel = push + up * fx.rng.range(toy.lift.0, toy.lift.1);
        let body = Body {
            pos: middle,
            vel,
            turn: prop.turn,
            spin: up.cross(push).normalize_or(Vec3::X) * -6.0 + fx.rng.ball() * 11.0,
            feel: toy.feel,
            scale: prop.scale,
            lane: prop.lane,
            s: prop.s,
            left: fx.rng.range(LASTS.0, LASTS.1),
            rest: REST,
            mesh: prop.mesh,
            tints: prop.tints,
            whole: Some(kind),
        };
        if near {
            dress(kind, &body, push, fx);
        }
        if matches!(toy.burst, Burst::Spout) {
            if self.spouts.len() == SPOUTS {
                self.spouts.remove(0);
            }
            self.spouts.push(Spout { at: middle - up * prop.stands * prop.scale, up, left: SPOUT_LASTS });
        }
        if kind != PropKind::Balloon && !(breaks && self.shatter(kind, body, vel, fx)) {
            self.bodies.add(body);
        }
        for k in 0..self.links.len() {
            let (a, b) = self.links[k];
            let other = if a as usize == i {
                b
            } else if b as usize == i {
                a
            } else {
                continue;
            };
            let next = &mut self.props[other as usize];
            if next.state != State::Asleep {
                continue;
            }
            let away = (next.middle - middle).normalize_or(up);
            let push = push * fx.rng.range(0.72, 0.98) + away * fx.rng.range(2.0, 6.0) + fx.rng.ball() * 1.5;
            next.state = State::Waking { wait: fx.rng.range(RIPPLE.0, RIPPLE.1), push };
        }
    }

    // Swaps a thing for its pieces. False for the kinds that do not break
    fn shatter(&mut self, kind: PropKind, body: Body, vel: Vec3, fx: &mut Fx) -> bool {
        let parts = TOYS[kind as usize].parts;
        for &(piece, count) in parts {
            for _ in 0..count {
                let out = fx.rng.ball();
                let lift = if matches!(piece, Piece::Lid | Piece::Parasol) { 7.0 } else { 0.0 };
                self.bodies.add(Body {
                    pos: body.pos + out * 0.35 * body.scale,
                    vel: vel * fx.rng.range(0.85, 1.1) + out * 7.0 + Vec3::Y * lift,
                    spin: fx.rng.ball() * 22.0,
                    feel: Feel { radius: PIECES[piece as usize].1, mass: 0.3, bounce: 0.45, grip: 0.5, drag: 0.15 },
                    left: fx.rng.range(1.3, 2.4),
                    rest: REST * 3.0,
                    mesh: self.pieces[piece as usize],
                    tints: if piece == Piece::Leaf { tints(kind, fx.rng.below(99)) } else { body.tints },
                    whole: None,
                    ..body
                });
            }
        }
        !parts.is_empty()
    }

    // Everything the player hit this step, as one blow: events, a wallop, a held breath and a shake
    fn tell(&self, moment: &Moment, vel: Vec3, fx: &mut Fx) {
        let hits = moment.kinds.iter().enumerate().filter(|(_, s)| **s > 0.0).take(MOST_EVENTS);
        for (kind, strength) in hits {
            fx.say(Event::Smash, moment.at, kind as f32, *strength, 0.0);
        }
        let power = moment.strongest;
        if power <= 0.0 {
            return;
        }
        let first = power > 0.3;
        fx.shake.add(if first { 0.15 + 0.3 * power } else { 0.08 });
        if first {
            fx.wallop(moment.at, vel * 0.85, power);
            fx.poof(moment.at, vel * 0.8, WHITE, power * 0.5);
            let way = fx.rng.signed();
            fx.shake.kick(Vec3::new(0.02, 0.0, 0.03 * way) * power);
            fx.stop(0.02 + 0.05 * power);
            if power > 0.7 {
                fx.confetti(moment.at, vel * 0.9 + Vec3::Y * 6.0, 0.3 * power);
            }
        }
    }

    pub fn draw(&self, eye: Vec3, queue: &mut Queue) {
        for (i, prop) in self.props.iter().enumerate() {
            let far = prop.middle.distance_squared(eye);
            if prop.state == State::Gone || far > FAR * FAR {
                continue;
            }
            let mut turn = prop.turn;
            let mut at = prop.middle;
            if prop.kind == PropKind::Balloon {
                // Sways about the foot of its string
                let sway = |hz: f32, apart: f32| wave(self.clock * hz + i as f32 * apart) * BALLOON_SWAY;
                let lean = Quat::from_scaled_axis(Vec3::new(sway(0.31, 0.21), 0.0, sway(0.43, 0.37)));
                let string = prop.up * prop.stands * prop.scale;
                at = at - string + lean * string;
                turn = lean * turn;
            }
            let size = prop.scale * ramp(FAR, FAR * 0.9, far.sqrt());
            let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), turn, at);
            queue.push(prop.mesh, place, prop.tints[0], prop.tints[1]);
        }
        for body in &self.bodies.live {
            let size = body.size() * ramp(CLOSE.0, CLOSE.1, body.pos.distance(eye));
            let place = Affine3A::from_scale_rotation_translation(Vec3::splat(size), body.turn, body.pos);
            queue.push(body.mesh, place, body.tints[0], body.tints[1]);
        }
    }
}

// The particles a kind of thing goes off with
fn dress(kind: PropKind, body: &Body, push: Vec3, fx: &mut Fx) {
    let (at, carry) = (body.pos, push * 0.85);
    let mut throw = |look: &Look, count: usize, wide: f32| {
        for _ in 0..count {
            fx.particles.add(look, at, carry + fx.rng.ball() * wide + Vec3::Y * 3.0, &mut fx.rng);
        }
    };
    match TOYS[kind as usize].burst {
        Burst::Quiet => {}
        Burst::Bits(colors) => throw(&Look { colors, ..BITS }, 8, 7.0),
        Burst::Spout => throw(&SPOUT, 24, 6.0),
        Burst::Snow => {
            throw(&FLURRY, 12, 6.0);
            fx.poof(at, carry, WHITE, 0.6);
        }
        Burst::Party => {
            fx.confetti(at, carry + Vec3::Y * 5.0, 0.3);
            fx.sparkle(at, carry, STAR_GOLD, 0.4);
        }
        Burst::Pop => fx.pop(at, carry * 0.8, body.tints[0]),
        Burst::Glint(color) => fx.sparkle(at, carry, color, 0.1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::{PropSpot, Spot, generate::generate};
    use crate::events::EVENT_FLOATS;
    use crate::render::Meshes;

    fn stacked(count: usize) -> Course {
        let mut course = generate(1);
        let f = course.lanes[0].frame(60.0);
        course.props = (0..count)
            .map(|i| {
                let kind = [PropKind::Crate, PropKind::BeachBall, PropKind::Present, PropKind::Barrel][i % 4];
                let (x, high) = ((i % 5) as f32 - 2.0, (i / 5) as f32);
                PropSpot { kind, pos: f.point(x) + f.up * high, yaw: 0.0, scale: 1.0, spot: Spot { lane: 0, s: 60.0, x }, look: i }
            })
            .collect();
        course
    }

    #[test]
    fn a_whole_stack_goes_and_the_player_barely_slows() {
        for dt in [1.0 / 144.0, 1.0 / 60.0, 1.0 / 20.0] {
            let course = stacked(15);
            let mut smash = Smash::new(&Library::from_disk(&mut Meshes::default()));
            smash.reset(&course);
            let mut fx = Fx::default();
            let (mut s, mut speed, mut told) = (30.0, 26.0, 0);
            while s < 100.0 {
                let f = course.lanes[0].frame(s);
                fx.events.clear();
                let keep = smash.step(&course, &[(f.point(0.0) + f.up * 0.45, f.tangent * speed)], dt, &mut fx);
                let said = fx.events.floats.len() / EVENT_FLOATS;
                assert!(said <= MOST_EVENTS && keep >= 1.0 - MOST_TOLL - 1e-4);
                assert!(s > 55.0 || smash.bodies.live.is_empty(), "something woke by itself");
                told += said;
                speed *= keep;
                s += speed * dt;
            }
            assert!(told > 0);
            assert!(smash.props.iter().all(|p| p.state == State::Gone), "some of the stack still stands at dt {dt}");
            assert!(speed > 26.0 * 0.8, "slowed to {speed}");
        }
    }

    #[test]
    fn a_rider_sliding_under_a_balloon_pops_it() {
        let mut course = stacked(1);
        course.props[0].kind = PropKind::Balloon;
        course.props[0].pos = course.lanes[0].frame(60.0).pos;
        let mut smash = Smash::new(&Library::from_disk(&mut Meshes::default()));
        smash.reset(&course);
        let f = course.lanes[0].frame(60.0);
        smash.step(&course, &[(f.pos + f.up * 0.45, f.tangent * 26.0)], 1.0 / 60.0, &mut Fx::default());
        assert!(smash.props[0].state == State::Gone && smash.bodies.live.is_empty());
    }
}
