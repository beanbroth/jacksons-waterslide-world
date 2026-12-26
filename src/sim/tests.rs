use super::*;
use crate::core::Rng;
use crate::course::{Course, Ending, Exit, Flavor, Frame, Lane, Spot, generate, pour};
use crate::events::{EVENT_FLOATS, Event};
use crate::fx::Fx;
use crate::game::SUBSTEP;
use crate::render::Meshes;
use glam::Vec3;

const RADIUS: f32 = 3.4;
const FLAT: f32 = 0.8;
const POP: f32 = 0.15;
// Least height on wings, and the most that velocity may change from one step to the next off the slide
const LOW: f32 = 0.35;
const JERK: f32 = 20.0;

// Frames along a path given as metres right of a straight line heading down -z
fn lane(from: Vec3, count: usize, right: impl Fn(f32) -> f32, shape: impl Fn(f32) -> (f32, u8, f32, f32)) -> Vec<Frame> {
    let mut y = from.y;
    let mut frames = Vec::new();
    for i in 0..=count {
        let s = i as f32;
        let (flat, lanes, ridge, pitch) = shape(s);
        let run = Vec3::new(right(s + 0.5) - right(s - 0.5), pitch, -1.0).normalize();
        let side = run.cross(Vec3::Y).normalize();
        frames.push(Frame { pos: Vec3::new(from.x + right(s), y, from.z - s), tangent: run, up: side.cross(run), right: side, flat, radius: RADIUS, lanes, ridge });
        y += pitch;
    }
    frames
}

// A trunk that splits in two, the branches bowing apart and meeting again, then a ramp, a stretch and the last ramp
fn forked() -> Course {
    use crate::core::ramp;
    let half = FLAT + RADIUS * 0.94;
    let wide = 2.0 * half - RADIUS * 0.94;
    let lift = |s: f32, end: f32| -0.13 + 0.52 * ramp(end - 24.0, end, s);
    let trunk = lane(Vec3::new(0.0, 150.0, 0.0), 160, |_| 0.0, |s| {
        (FLAT + (wide - FLAT) * ramp(90.0, 135.0, s), if s > 100.0 { 2 } else { 1 }, ramp(130.0, 160.0, s), -0.13)
    });
    let end = trunk[160].pos;
    let bow = |s: f32| 6.0 * ramp(0.0, 60.0, s) * ramp(120.0, 60.0, s);
    let left = lane(end, 120, |s| -half - bow(s), |_| (FLAT, 1, 0.0, -0.13));
    let right = lane(end, 120, |s| half + bow(s), |_| (FLAT, 1, 0.0, -0.13));
    let meet = Vec3::new(0.0, left[120].pos.y, left[120].pos.z);
    let after = lane(meet, 160, |_| 0.0, |s| {
        (wide - (wide - FLAT) * ramp(30.0, 80.0, s), if s < 60.0 { 2 } else { 1 }, ramp(30.0, 0.0, s), lift(s, 160.0))
    });
    let last = lane(after[160].pos + Vec3::new(3.0, -9.0, -28.0), 160, |s| 8.0 * ramp(20.0, 100.0, s), |s| (FLAT, 1, 0.0, lift(s, 160.0)));
    let foot = last[160].pos;
    let lanes: Vec<Lane> = [
        (trunk, vec![Exit { lane: 1, offset: -half }, Exit { lane: 2, offset: half }], 0.0, false),
        (left, vec![Exit { lane: 3, offset: half }], 160.0, false),
        (right, vec![Exit { lane: 3, offset: -half }], 160.0, false),
        (after, vec![Exit { lane: 4, offset: 0.0 }], 280.0, true),
        (last, vec![], 440.0, true),
    ]
    .into_iter()
    .map(|(frames, exits, start, jump)| Lane { frames, stream: Vec::new(), exits, flavor: Flavor::Trunk, start, scale: 1.0, jump })
    .collect();
    let boosts = vec![Spot { lane: 1, s: 40.0, x: 0.0 }];
    let pool = Vec3::new(foot.x, 0.0, foot.z - 30.0);
    let mut course = Course { level: 0, lanes, length: 600.0, pool, ending: Ending::Pool, hole: None, wings: None, stars: vec![], props: vec![], boosts, leaps: vec![], loops: vec![], bounce: None };
    pour(&mut course);
    course
}

#[derive(Clone, Copy, Debug)]
pub enum Hand {
    Still,
    Left,
    Right,
    Wild,
    Finger,
}

pub const HANDS: [Hand; 5] = [Hand::Still, Hand::Left, Hand::Right, Hand::Wild, Hand::Finger];

impl Hand {
    // What it does next
    pub fn input(self, rng: &mut Rng, dt: f32) -> Input {
        let axis = [0.0, -1.0, 1.0, rng.below(3) as f32 - 1.0, 0.0][self as usize];
        Input { axis, drag: if matches!(self, Hand::Finger) { rng.signed() * 25.0 * dt } else { 0.0 } }
    }
}

// Seconds to the pool. Fails on any jump the rider's speed does not explain
// `wings` are put on again whenever they can be, at any moment
fn run(course: &Course, hand: Hand, fps: f32, wings: bool) -> f32 {
    let mut rider = Rider::new(course, Spot { lane: 0, s: 4.0, x: 0.0 });
    rider.player = true;
    let (mut fx, mut rng) = (Fx::default(), Rng::new(course.level as u64 + fps as u64));
    // As the game splits a frame
    let dt = 1.0 / fps / (1.0 / fps / SUBSTEP).ceil();
    let (mut time, mut turn, mut input, mut gone) = (0.0, 0.0, Input::default(), 0.0);
    let (mut wait, mut flights, mut low) = (rng.range(0.0, 12.0), 0, LOW);
    let above = |r: &Rider| (r.pos - course.frame(r.spot).pos).dot(course.frame(r.spot).up);
    while !rider.mode.past() {
        if wings && rider.soar <= 0.0 {
            wait -= dt;
        }
        if wait < 0.0 && rider.can_soar(course) {
            // A landing's dip may still have it lower
            low = if rider.mode == Mode::Slide { above(&rider).min(LOW) } else { LOW };
            rider.soar(course, &mut fx);
            (wait, flights) = (rng.range(0.0, 6.0), flights + 1);
        }
        turn -= dt;
        if turn <= 0.0 {
            turn = rng.range(0.1, 0.8);
            input = hand.input(&mut rng, dt);
        }
        let (pos, vel, mode) = (rider.pos, rider.vel, rider.mode);
        rider.step(course, input, dt, &mut fx);
        let moved = rider.pos - pos;
        assert!(rider.seam() < 1.4, "level {} {hand:?}: {:.1} m off its seat at {:?}", course.level, rider.seam(), rider.spot);
        let off = (moved - rider.vel * dt).length().min((moved - vel * dt).length());
        assert!(
            rider.pos.is_finite() && off < if rider.mode == mode { POP } else { 0.3 },
            "level {} {hand:?} {fps} fps: popped {off:.2} m at {time:.2} s, {:?} {:?}",
            course.level, rider.spot, rider.mode
        );
        assert!(moved.length() < 70.0 * dt, "level {} {hand:?}: {:.1} m/s at {:?} {:?}", course.level, moved.length() / dt, rider.spot, rider.mode);
        // A finger pulls at up to 25 m/s
        let (jerk, most) = ((rider.vel - vel).length(), if matches!(hand, Hand::Finger) { JERK * 2.0 } else { JERK });
        assert!(
            rider.mode != mode || mode == Mode::Slide || mode.past() || jerk < most,
            "level {} {hand:?} {fps} fps: jerked by {jerk:.1} m/s at {time:.2} s, {:?} {mode:?}",
            course.level, rider.spot
        );
        if rider.mode == Mode::Slide {
            let edge = course.frame(rider.spot).half_width();
            assert!(rider.spot.x.abs() < edge, "level {} {hand:?}: over the rim at {:?}", course.level, rider.spot);
        }
        if rider.mode == Mode::Soar {
            let f = course.frame(rider.spot);
            let (aside, high) = ((rider.pos - f.pos).dot(f.right).abs(), above(&rider));
            let over = rider.wings.is_some_and(|w| w.over_gap().is_some());
            let what = format!("level {} {hand:?} {fps} fps: {high:.2} m up and {aside:.1} m aside at {:?}", course.level, rider.spot);
            assert!(rider.distance(course) > gone - 0.5, "{what} going backwards");
            assert!(over || (low..9.0).contains(&high) && aside < f.half_width() + 1.0, "{what}");
        }
        gone = rider.distance(course);
        time += dt;
        assert!(time < 120.0, "level {} {hand:?} {fps} fps: stuck at {:?} {:?}", course.level, rider.spot, rider.mode);
    }
    assert!(!wings || flights > 0, "level {} never flew", course.level);
    time
}

#[test]
fn every_hand_reaches_the_pool() {
    let courses = std::iter::once(forked()).chain((1..=12).chain([20, 30, 40]).map(generate::generate));
    for course in courses {
        for hand in HANDS {
            let times = [30.0, 120.0].map(|fps| run(&course, hand, fps, false));
            println!("level {} {hand:?} {:.0} m {times:.1?}", course.level, course.length);
            for time in times {
                // The test course is a short one
                let least = if course.level > 0 { 45.0 } else { 20.0 };
                assert!((least..85.0).contains(&time), "level {} {hand:?} took {time:.1} s over {:.0} m", course.level, course.length);
            }
        }
    }
}

#[test]
fn wings_take_every_hand_to_the_pool() {
    let courses = std::iter::once(forked()).chain((1..=40).map(generate::generate));
    for course in courses {
        for hand in HANDS {
            let times = [30.0, 60.0, 90.0, 144.0].map(|fps| run(&course, hand, fps, true));
            println!("level {} {hand:?} {:.0} m on wings {times:.1?}", course.level, course.length);
        }
    }
}

#[test]
fn jumps_hang_and_land() {
    let course = forked();
    for x in [-3.0, 0.0, 3.0] {
        for (speed, axis) in [(16.0, 0.0), (26.0, 1.0), (26.0, -1.0), (38.0, 1.0)] {
            let mut rider = Rider::new(&course, Spot { lane: 3, s: 140.0, x });
            (rider.player, rider.speed) = (true, speed);
            let mut fx = Fx::default();
            let mut air = 0.0;
            for _ in 0..600 {
                rider.step(&course, Input { axis, drag: 0.0 }, 1.0 / 120.0, &mut fx);
                air += if rider.mode == Mode::Fly { 1.0 / 120.0 } else { 0.0 };
                if rider.spot.lane == 4 {
                    break;
                }
            }
            let landed = fx.events.floats.chunks(EVENT_FLOATS).any(|e| e[0] == Event::Land as u32 as f32);
            let edge = course.frame(rider.spot).half_width();
            assert!(landed && (1.15..2.0).contains(&air), "x {x} speed {speed}: {air:.2} s in the air");
            assert!(rider.spot.x.abs() < edge * 0.85, "x {x} speed {speed}: landed at {:.1} of {edge:.1}", rider.spot.x);
        }
    }
}

#[test]
fn steering_crosses_the_slide_quickly() {
    let course = forked();
    let mut rider = Rider::new(&course, Spot { lane: 0, s: 4.0, x: 0.0 });
    let mut fx = Fx::default();
    let steer = |rider: &mut Rider, axis: f32, seconds: f32, fx: &mut Fx| {
        for _ in 0..(seconds * 120.0) as usize {
            rider.step(&course, Input { axis, drag: 0.0 }, 1.0 / 120.0, fx);
        }
    };
    let mut time = 0.0;
    while rider.spot.x > -3.2 && time < 1.0 {
        steer(&mut rider, -1.0, 1.01 / 120.0, &mut fx);
        time += 1.0 / 120.0;
    }
    let left = rider.spot.x;
    assert!(left < -3.2, "held left only reached {left:.2}");
    time = 0.0;
    while rider.spot.x < -left * 0.92 {
        steer(&mut rider, 1.0, 1.01 / 120.0, &mut fx);
        time += 1.0 / 120.0;
    }
    assert!((0.38..0.52).contains(&time), "full width took {time:.2} s");
    let peak = rider.spot.x;
    steer(&mut rider, 0.0, 0.25, &mut fx);
    assert!(rider.mode == Mode::Rim || rider.spot.x < peak + 0.5, "let go at {peak:.2} and went on to {:.2}", rider.spot.x);
}

// Down the middle of the stream against down the wall beside it, over the same straight run
#[test]
fn the_stream_is_the_fast_way() {
    let course = forked();
    let cruise = |side: f32| {
        let mut rider = Rider::new(&course, Spot { lane: 0, s: 4.0, x: 0.0 });
        let mut fx = Fx::default();
        let mut wet = 0.0;
        while rider.spot.s < 85.0 {
            let water = course.lanes[0].stream(rider.spot.s);
            let drag = water.x + side * (course.frame(rider.spot).half_width() - 0.5) - rider.spot.x;
            rider.step(&course, Input { axis: 0.0, drag: drag.clamp(-0.2, 0.2) }, SUBSTEP, &mut fx);
            wet = rider.wet;
        }
        (rider.speed, wet)
    };
    let ((fast, wet), (slow, dry)) = (cruise(0.0), cruise(1.0));
    assert!(wet > 0.95 && dry < 0.05, "wet {wet:.2} in the stream and {dry:.2} beside it");
    assert!((1.15..1.27).contains(&(fast / slow)), "{fast:.1} m/s in the stream and {slow:.1} beside it");
}

// Hands off, the water takes a rider across with it
#[test]
fn the_stream_carries_riders_along() {
    let mut course = forked();
    let mut end = |shift: f32| {
        for (i, water) in course.lanes[0].stream.iter_mut().enumerate() {
            water.x = shift * crate::core::ramp(10.0, 60.0, i as f32);
        }
        let mut rider = Rider::new(&course, Spot { lane: 0, s: 4.0, x: 0.0 });
        let mut fx = Fx::default();
        while rider.spot.s < 60.0 {
            rider.step(&course, Input::default(), SUBSTEP, &mut fx);
        }
        rider.spot.x
    };
    let (left, still, right) = (end(-1.5), end(0.0), end(1.5));
    assert!(left < still - 0.2 && right > still + 0.2, "ends at {left:.2}, {still:.2} and {right:.2}");
}

#[test]
fn both_paths_are_taken() {
    let course = forked();
    for (hand, lane) in [(-1.0, 1), (1.0, 2)] {
        let mut rider = Rider::new(&course, Spot { lane: 0, s: 60.0, x: 0.0 });
        let mut fx = Fx::default();
        while rider.spot.lane == 0 {
            rider.step(&course, Input { axis: hand, drag: 0.0 }, 1.0 / 60.0, &mut fx);
        }
        assert_eq!(rider.spot.lane, lane);
    }
}

// The whole crowd over a race with an AI player: no pops, a fair place and a camera that stays out of the slide
#[test]
fn the_crowd_races() {
    let mut meshes = Meshes::default();
    let wardrobe = crate::character::Wardrobe::new(&mut meshes);
    let mut crowd = Crowd::new(&mut meshes);
    for course in std::iter::once(forked()).chain([1, 2, 3, 5, 7, 12, 20, 40].map(generate::generate)) {
        crowd.reset(&course, &wardrobe, None);
        let mut player = Rider::new(&course, Spot { lane: 0, s: 4.0, x: 0.0 });
        player.player = true;
        let mut camera = Camera::default();
        camera.cut(&player);
        let mut fx = Fx::default();
        let dt = SUBSTEP;
        let mut last: Vec<(Vec3, Vec3, f32)> = Vec::new();
        let (mut time, mut eye, mut flying) = (0.0, None, 0);
        let (mut wet, mut slid) = (0.0, 0.0);
        while !matches!(player.mode, Mode::Pool | Mode::Floor) && time < 120.0 {
            let input = crowd.autopilot(&course, &player, dt);
            player.step(&course, input, dt, &mut fx);
            crowd.step(&course, &mut player, dt, &mut fx);
            fx.step(dt);
            last.resize(crowd.riders().count(), (Vec3::ZERO, Vec3::ZERO, f32::MIN));
            for ((rider, there), last) in crowd.riders().zip(&mut last) {
                let at = rider.distance(&course);
                let fresh = !there || at - last.2 > 60.0;
                let off = (rider.pos - last.0 - rider.vel * dt).length().min((rider.pos - last.0 - last.1 * dt).length());
                let loose = matches!(rider.mode, Mode::Fall | Mode::Floor);
                assert!(off < POP || fresh || loose, "level {}: another rider popped {off:.2} m at {:?}", course.level, rider.spot);
                *last = (rider.pos, rider.vel, at);
            }
            for (rider, _) in crowd.riders().filter(|(r, there)| *there && r.mode == Mode::Slide) {
                (wet, slid) = (wet + rider.wet, slid + 1.0);
            }
            flying = flying.max(crowd.riders().filter(|(r, there)| *there && r.mode == Mode::Fly && r.pos.distance(player.pos) < 25.0).count());
            let view = camera.follow(&course, &player, 1.78, time, &Default::default(), dt);
            if let Some(last) = eye {
                let step = view.eye.distance(last);
                assert!(step < if player.mode.past() { 75.0 } else { 60.0 } * dt, "level {}: the camera jumped {step:.2} m at {time:.2} s, {:?} {:?}", course.level, player.spot, player.mode);
            }
            eye = Some(view.eye);
            for (i, f) in course.lanes.iter().enumerate().flat_map(|(i, l)| l.frames.iter().map(move |f| (i, f))) {
                let off = view.eye - f.pos;
                if off.dot(f.tangent).abs() < 0.6 && off.dot(f.right).abs() < f.half_width() + 0.5 {
                    let height = (view.eye - f.point(off.dot(f.right))).dot(f.up);
                    assert!(!(-3.0..1.0).contains(&height), "level {}: camera {height:.1} m over lane {i} at {time:.2} s", course.level);
                }
            }
            time += dt;
        }
        println!("level {}: a race of {time:.1} s, place {}, the others in the stream {:.2} of the time", course.level, crowd.place(), wet / slid);
        assert!(matches!(player.mode, Mode::Pool | Mode::Floor));
        assert!(crowd.place() <= 3, "level {}: place {}", course.level, crowd.place());
        assert!(flying > 3, "level {}: only {flying} flew together", course.level);
        assert!(wet / slid > 0.7, "level {}: the others are in the stream {:.2} of the time", course.level, wet / slid);
    }
}

// The eye goes under every arch it comes to, not through its top or legs, and stays by the rider
#[test]
fn the_camera_ducks_under_arches() {
    for course in [1, 2, 4, 6, 9].map(generate::generate) {
        for (aspect, axis) in [(0.43, 0.0), (0.46, 1.0), (1.0, -1.0), (1.78, 0.0), (1.78, 1.0), (2.33, -1.0)] {
            let mut rider = Rider::new(&course, Spot { lane: 0, s: 4.0, x: 0.0 });
            let mut camera = Camera::default();
            camera.cut(&rider);
            let mut fx = Fx::default();
            let mut last = None;
            while !matches!(rider.mode, Mode::Pool | Mode::Floor) {
                rider.step(&course, Input { axis, drag: 0.0 }, SUBSTEP, &mut fx);
                let eye = camera.follow(&course, &rider, aspect, 0.0, &Default::default(), SUBSTEP).eye;
                let what = format!("level {} at {aspect}, {:?} {:?}", course.level, rider.spot, rider.mode);
                let looping = course.loops.iter().any(|l| l.keeps(rider.spot.lane, rider.spot.s));
                let most = if super::bounce::clock(&course, &rider).is_some() { 56.0 } else if looping { 42.0 } else { 21.0 };
                assert!(eye.distance(rider.pos) < most, "{what}: the eye is {:.1} m away", eye.distance(rider.pos));
                let Some(last) = last.replace(eye) else { continue };
                assert!(eye.distance(last) < if rider.mode.past() { 75.0 } else { 70.0 } * SUBSTEP, "{what}: the eye jumped {:.2} m", eye.distance(last));
                for (_, f) in super::camera::arches(&course) {
                    let (off, along) = (eye - f.pos, (last - f.pos).dot(f.tangent));
                    let (x, y) = (off.dot(f.right).abs() / f.half_width(), off.dot(f.up));
                    if along < 0.0 && off.dot(f.tangent) >= 0.0 && x < 1.3 && (-6.0..14.0).contains(&y) {
                        assert!(x < 0.55 && y < 4.8, "{what}: through an arch, {x:.2} of the way to its leg and {y:.1} m up");
                    }
                }
            }
        }
    }
}

// However close together boosters lie, each of them fires
#[test]
fn boosters_in_a_row_all_fire() {
    let mut course = generate::generate(1);
    let lane = (0..course.lanes.len()).max_by(|a, b| course.lanes[*a].len().total_cmp(&course.lanes[*b].len())).unwrap_or(0);
    let from = course.lanes[lane].len() * 0.3;
    for count in [2, 5] {
        course.boosts = (0..count).map(|i| Spot { lane, s: from + 6.0 * i as f32, x: 0.0 }).collect();
        for fps in [30.0, 60.0, 144.0] {
            let (mut rider, mut fx) = (Rider::new(&course, Spot { lane, s: from - 5.0, x: 0.0 }), Fx::default());
            (rider.player, rider.speed) = (true, 24.0);
            let (mut fired, mut last) = (0, rider.speed);
            while rider.spot.s < from + 6.0 * count as f32 {
                fx.events.floats.clear();
                let x = rider.spot.x;
                rider.step(&course, Input { axis: 0.0, drag: -x }, (1.0_f32 / fps).min(SUBSTEP), &mut fx);
                let now = fx.events.floats.chunks(EVENT_FLOATS).filter(|e| e[0] == Event::Boost as u32 as f32).count();
                assert!(now == 0 || rider.speed > last || rider.speed > 50.0, "{count} at {fps}: {last} to {}", rider.speed);
                (fired, last) = (fired + now, rider.speed);
            }
            assert_eq!(fired, count, "at {fps} fps");
        }
    }
}
