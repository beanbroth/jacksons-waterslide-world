use super::tests::HANDS;
use super::{BALL, Camera, Input, Mode, Rider};
use crate::core::Rng;
use crate::course::loops::{LONG, RUN_IN, RUN_OUT};
use crate::course::{Course, Spot, generate::generate};
use crate::fx::{Fx, Shake};
use glam::Vec3;

const LEAST_SPEED: f32 = 20.0;
// Metres that the eye keeps from the slide's inside and from its shell
const CLEAR: f32 = 0.8;

fn looped() -> impl Iterator<Item = Course> {
    (1..=40).map(generate).filter(|c| !c.loops.is_empty())
}

// On to the straight before a level's loops
fn coming(course: &Course, x: f32) -> Rider {
    let l = course.loops[0];
    let mut rider = Rider::new(course, Spot { lane: l.lane, s: l.from - RUN_IN - 25.0, x });
    (rider.player, rider.speed) = (true, super::CRUISE);
    rider
}

#[test]
fn every_hand_gets_round() {
    let mut slowest = f32::MAX;
    for course in looped() {
        let last = *course.loops.last().unwrap();
        for hand in HANDS {
            for fps in [30.0, 60.0, 90.0, 144.0] {
                let dt = 1.0 / fps / (1.0_f32 / fps / crate::game::SUBSTEP).ceil();
                let (mut rider, mut fx, mut rng) = (coming(&course, 0.0), Fx::default(), Rng::new(fps as u64));
                let (mut input, mut turn, mut time) = (Input::default(), 0.0, 0.0);
                while rider.spot.s < last.to() + RUN_OUT {
                    turn -= dt;
                    if turn <= 0.0 {
                        turn = rng.range(0.1, 0.8);
                        input = hand.input(&mut rng, dt);
                    }
                    let (pos, along, before, mode) = (rider.pos, rider.along, rider.spot, rider.mode);
                    rider.step(&course, input, dt, &mut fx);
                    let what = format!("level {} {hand:?} {fps} fps at {:?}", course.level, rider.spot);
                    // Over the rim and back is fine away from the loops
                    if (rider.mode == Mode::Rim || mode == Mode::Rim) && rider.spot.lane == last.lane && !(course.loops[0].from - 10.0..last.to() + 4.0).contains(&rider.spot.s) {
                        continue;
                    }
                    let moved = (rider.pos - pos) / dt;
                    assert!(rider.mode == Mode::Slide && rider.spot.lane == last.lane && rider.spot.s > before.s, "{what}: {:?}", rider.mode);
                    assert!((moved - rider.vel).length() * dt < 0.15, "{what}: popped {:.2} m", (moved - rider.vel).length() * dt);
                    assert!(moved.dot(along) > LEAST_SPEED * 0.8 && moved.length() < 60.0, "{what}: {:.1} m/s", moved.length());
                    let f = course.frame(rider.spot);
                    assert!((rider.pos - rider.ground).dot(rider.up) > BALL - 0.01 && rider.spot.x.abs() < f.half_width(), "{what}: off the slide");
                    if course.looping(rider.spot.lane, rider.spot.s) > 0.9 {
                        slowest = slowest.min(rider.speed);
                    }
                    time += dt;
                    assert!(time < 14.0, "{what}: stuck");
                }
            }
        }
    }
    println!("slowest {slowest:.1} m/s");
    assert!(slowest > LEAST_SPEED);
}

#[test]
fn the_camera_goes_round_clear_of_the_slide() {
    for course in looped() {
        let last = *course.loops.last().unwrap();
        for (aspect, axis) in [(0.46, 0.0), (0.46, 1.0), (1.78, 0.0), (1.78, -1.0)] {
            for (calm, wings) in [(false, false), (true, false), (false, true)] {
                let (mut rider, mut fx, mut camera) = (coming(&course, 0.0), Fx::default(), Camera::default());
                camera.cut(&rider);
                let mut shake = Shake::default();
                shake.off = calm;
                let (mut eye, mut turned): (Option<Vec3>, Option<Vec3>) = (None, None);
                if wings {
                    rider.soar(&course, &mut fx);
                }
                while rider.spot.lane == last.lane && rider.spot.s < last.to() + RUN_OUT {
                    let dt = crate::game::SUBSTEP;
                    rider.step(&course, Input { axis, drag: 0.0 }, dt, &mut fx);
                    let view = camera.follow(&course, &rider, aspect, 0.0, &shake, dt);
                    let what = format!("level {} at {aspect} calm {calm} wings {wings} {:.0} m into it", course.level, rider.spot.s - course.loops[0].from);
                    let look = (view.target - view.eye).normalize();
                    if let (Some(eye), Some(turned)) = (eye, turned) {
                        assert!(view.eye.distance(eye) < if wings { 95.0 } else { 75.0 } * dt, "{what}: the eye goes {:.0} m/s", view.eye.distance(eye) / dt);
                        assert!(look.angle_between(turned) < if wings { 4.5 } else { 3.4 } * dt, "{what}: the view turns {:.1} a second", look.angle_between(turned) / dt);
                    }
                    (eye, turned) = (Some(view.eye), Some(look));
                    let to = rider.pos - view.eye;
                    let (up, tall) = (view.up.reject_from_normalized(look).normalize(), (view.fov * 0.5).tan());
                    let (x, y) = (to.dot(look.cross(up)) / to.dot(look) / tall / aspect, to.dot(up) / to.dot(look) / tall);
                    let started = rider.spot.s > course.loops[0].from - RUN_IN + 30.0;
                    assert!(!started || to.dot(look) > 0.0 && x.abs() < 0.9 && y.abs() < 0.9, "{what}: out of view at {x:.2} {y:.2}");
                    assert!(to.length() < 42.0, "{what}: {:.0} m away", to.length());
                    for f in &course.lanes[last.lane].frames {
                        let off = view.eye - f.pos;
                        let x = off.dot(f.right);
                        if off.dot(f.tangent).abs() < 0.6 && x.abs() < f.half_width() + CLEAR {
                            let height = off.dot(f.up) - f.profile(x).0;
                            assert!(!(-CLEAR..CLEAR).contains(&height), "{what}: {height:.1} m over the slide");
                        }
                    }
                }
            }
        }
    }
}

// How much of the loops' way round the rider is seen from, not hidden behind a wall
#[test]
fn riders_are_seen_all_the_way_round() {
    let course = generate(1);
    let l = course.loops[0];
    let lane = &course.lanes[l.lane];
    for (aspect, calm) in [(0.46, false), (0.46, true), (1.78, false), (1.78, true)] {
        let (mut rider, mut fx, mut camera) = (coming(&course, 0.0), Fx::default(), Camera::default());
        camera.cut(&rider);
        let mut shake = Shake::default();
        shake.off = calm;
        let (mut seen, mut whole) = (0, 0);
        while rider.spot.s < l.to() {
            rider.step(&course, Input::default(), crate::game::SUBSTEP, &mut fx);
            let eye = camera.follow(&course, &rider, aspect, 0.0, &shake, crate::game::SUBSTEP).eye;
            if rider.spot.s < l.from {
                continue;
            }
            let head = rider.pos + rider.up * 0.7;
            let hidden = (1..60).map(|i| head.lerp(eye, i as f32 / 60.0)).any(|p| {
                (0..=LONG).map(|i| lane.frame(l.from + i as f32)).any(|f| {
                    let off = p - f.pos;
                    let x = off.dot(f.right);
                    let height = off.dot(f.up) - f.profile(x).0;
                    off.dot(f.tangent).abs() < 0.6 && x.abs() < f.half_width() && (-0.6..0.0).contains(&height)
                })
            });
            (seen, whole) = (seen + !hidden as usize, whole + 1);
        }
        println!("at {aspect} calm {calm} seen for {seen} of {whole}");
        assert!(seen as f32 > whole as f32 * 0.75, "at {aspect} calm {calm} seen for {seen} of {whole}");
    }
}
