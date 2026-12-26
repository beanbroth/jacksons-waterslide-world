use super::tests::HANDS;
use super::{BALL, Input, Mode, Rider};
use crate::core::Rng;
use crate::course::bounce::{Bounce, MAT};
use crate::course::{Course, Spot, generate::generate};
use crate::fx::Fx;

pub fn bouncy() -> impl Iterator<Item = (Course, Bounce)> {
    (1..=40).map(generate).filter_map(|c| c.bounce.map(|b| (c, b)))
}

// On to the ramp before the trampoline
pub fn coming(course: &Course, bounce: &Bounce, x: f32, speed: f32) -> Rider {
    let mut rider = Rider::new(course, Spot { lane: bounce.lane, s: course.lanes[bounce.lane].len() - 34.0, x });
    (rider.player, rider.speed) = (true, speed);
    rider
}

// Whatever they do, riders come down on the mat once and then on the next lane, without a jolt
#[test]
fn every_hand_bounces_across() {
    let (mut shortest, mut longest, mut widest) = (f32::MAX, 0.0_f32, 0.0_f32);
    for (course, bounce) in bouncy() {
        for (hand, (player, twist)) in HANDS.into_iter().flat_map(|h| [(true, 0.0), (false, -0.9), (false, 0.5)].map(|r| (h, r))) {
            for (fps, speed) in [(30.0, 26.0), (60.0, 18.0), (90.0, 44.0), (144.0, 57.0)] {
                let dt = 1.0 / fps / (1.0_f32 / fps / crate::game::SUBSTEP).ceil();
                let mut rider = coming(&course, &bounce, twist * 3.0, speed);
                (rider.player, rider.twist) = (player, twist);
                let (mut fx, mut rng) = (Fx::default(), Rng::new(fps as u64));
                let (mut input, mut turn, mut air, mut gone, mut landings) = (Input::default(), 0.0, 0.0, 0.0, 0);
                while rider.spot.lane == bounce.lane {
                    turn -= dt;
                    if turn <= 0.0 {
                        turn = rng.range(0.1, 0.8);
                        input = hand.input(&mut rng, dt);
                    }
                    let (pos, vel, mode) = (rider.pos, rider.vel, rider.mode);
                    rider.step(&course, input, dt, &mut fx);
                    let what = format!("level {} {hand:?} {fps} fps from {speed} m/s, {:?} after {air:.2} s", course.level, rider.mode);
                    let moved = (rider.pos - pos) / dt;
                    let off = (moved - rider.vel).length().min((moved - vel).length()) * dt;
                    assert!(off < 0.15, "{what}: popped {off:.2} m");
                    assert!(moved.length() < 72.0, "{what}: {:.0} m/s", moved.length());
                    let down = (rider.vel - vel).y.abs();
                    // The ramp sends them off its own way, and the slide catches them
                    assert!(air < 0.02 || rider.mode == Mode::Slide || down < 8.0, "{what}: jolted by {down:.1} m/s");
                    if rider.mode == Mode::Mat {
                        landings += (mode != Mode::Mat) as u32;
                        let from = (rider.pos - bounce.middle).with_y(0.0).length();
                        widest = widest.max(from);
                        assert!(from < MAT - 2.0, "{what}: {from:.1} m from its middle");
                        assert!(rider.pos.y < bounce.middle.y + BALL + 0.6, "{what}: {:.1} m over it", rider.pos.y - bounce.middle.y);
                    }
                    assert!(rider.distance(&course) >= gone - 0.01, "{what}: going backwards");
                    gone = rider.distance(&course);
                    air += if matches!(rider.mode, Mode::Fly | Mode::Mat) { dt } else { 0.0 };
                    assert!(air < 6.0, "{what}: stuck");
                }
                let edge = course.frame(rider.spot).half_width();
                assert!(landings == 1 && rider.mode == Mode::Slide, "level {} {hand:?}: {:?} after {landings}", course.level, rider.mode);
                assert!(rider.spot.x.abs() < edge * 0.85, "level {} {hand:?}: came down at {:.1} of {edge:.1}", course.level, rider.spot.x);
                (shortest, longest) = (shortest.min(air), longest.max(air));
            }
        }
    }
    println!("{shortest:.1} to {longest:.1} s, up to {widest:.1} m from the middle");
}
