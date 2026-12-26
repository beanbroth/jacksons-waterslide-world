use super::*;
use crate::course::{Course, Leap, Spot, generate::generate};
use crate::events::{EVENT_FLOATS, Event};
use crate::fx::Fx;
use crate::props::Stars;
use crate::render::Meshes;

fn said(fx: &Fx, event: Event) -> usize {
    fx.events.floats.chunks(EVENT_FLOATS).filter(|e| e[0] == event as u32 as f32).count()
}

// Holds the steering towards the next star of the row, as a player's eye does. Returns its stars caught and seconds in the air
fn follow(course: &Course, leap: &Leap, x: f32, speed: f32, fps: f32) -> (usize, usize, f32) {
    let row: Vec<_> = course.stars.iter().copied().filter(|s| s.spot.lane == leap.spot.lane && (-17.0..leap.arc.reach + 7.0).contains(&(s.spot.s - leap.spot.s))).collect();
    let mut course = generate(course.level);
    course.stars = row.clone();
    let mut stars = Stars::new(&mut Meshes::default());
    stars.reset(&course);
    let mut rider = Rider::new(&course, Spot { s: leap.spot.s - 45.0, x, ..leap.spot });
    (rider.player, rider.speed) = (true, speed);
    let (mut fx, mut air) = (Fx::default(), 0.0);
    while rider.spot.lane == leap.spot.lane && rider.spot.s < leap.spot.s + leap.arc.reach + 25.0 {
        let eye = rider.spot.s + rider.speed * 0.12;
        let next = row.iter().find(|s| s.spot.s > eye).unwrap_or(&row[row.len() - 1]);
        let axis = ((next.spot.x - rider.spot.x) * 0.8).clamp(-1.0, 1.0);
        rider.step(&course, Input { axis, drag: 0.0 }, 1.0 / fps, &mut fx);
        stars.step(rider.pos, false, 1.0 / fps, &mut fx);
        air += if rider.mode == Mode::Rim { 1.0 / fps } else { 0.0 };
    }
    (stars.count as usize, row.len(), air)
}

#[test]
fn rows_of_stars_lead_over_the_rim() {
    for level in 1..=15 {
        let course = generate(level);
        for leap in &course.leaps {
            for x in [-1.5, 0.0, 1.5] {
                for (speed, fps) in [(24.0, 90.0), (28.0, 60.0), (28.0, 120.0), (36.0, 90.0)] {
                    let (caught, all, air) = follow(&course, leap, x, speed, fps);
                    let what = format!("level {level} {:?} from {x} at {speed}: {caught} of {all}, {air:.2} s in the air", leap.spot);
                    assert!((0.8..1.7).contains(&air), "{what}");
                    assert!(caught + 1 >= all, "{what}");
                }
            }
        }
    }
}

// Anyone who swings from wall to wall gets up there, and nobody does by just sitting still
#[test]
fn swinging_clears_the_rim() {
    let mut still = 0;
    for level in 1..=8 {
        let course = generate(level);
        let mut jumps = [0, 0, 0];
        for (hand, jumps) in jumps.iter_mut().enumerate() {
            let mut rider = Rider::new(&course, Spot { lane: 0, s: 4.0, x: 0.0 });
            rider.player = true;
            let (mut fx, mut clock, mut top) = (Fx::default(), 0.0, 0.0_f32);
            while !rider.mode.past() {
                clock += 1.0 / 90.0;
                let axis = [0.0, if clock % 1.1 < 0.55 { 1.0 } else { -1.0 }, 1.0][hand];
                rider.step(&course, Input { axis, drag: 0.0 }, 1.0 / 90.0, &mut fx);
                if rider.mode == Mode::Rim {
                    let f = course.frame(rider.spot);
                    let rim = f.point(f.half_width());
                    let (over, out) = ((rider.pos - rim).dot(f.up), (rider.pos - f.pos).dot(f.right).abs() - f.half_width());
                    top = top.max(over);
                    assert!(over < 5.5 && out < 0.6, "level {level}: {over:.1} m over the rim and {out:.1} m outside");
                }
            }
            *jumps = said(&fx, Event::Rim);
            assert!(*jumps == 0 || top > 1.5, "level {level}: only {top:.1} m over the rim");
        }
        println!("level {level}: {jumps:?} over the rim: still, swinging, holding right");
        still += jumps[0];
        assert!(jumps[1] >= 6 && jumps[2] >= 6, "level {level}: {jumps:?}");
    }
    assert_eq!(still, 0);
}

// However slowly, whoever steers to a side goes up over the rim there, but for a loop and right before a rim ends
#[test]
fn steering_to_a_side_always_clears_the_rim() {
    for level in 1..=10 {
        let course = generate(level);
        let (mut tries, mut stuck) = (0, 0);
        for (lane, l) in course.lanes.iter().enumerate() {
            for s in (4..l.len() as usize).step_by(9).map(|s| s as f32) {
                if course.loops.iter().any(|l| l.lane == lane && s > l.from - 75.0 && s < l.to() + 5.0) {
                    continue;
                }
                for side in [-1.0, 1.0] {
                    let mut rider = Rider::new(&course, Spot { lane, s, x: 0.0 });
                    (rider.player, rider.speed) = (true, 15.0);
                    let (mut fx, mut left) = (Fx::default(), 1.3);
                    while left > 0.0 && rider.mode == Mode::Slide {
                        rider.step(&course, Input { axis: side, drag: 0.0 }, 1.0 / 60.0, &mut fx);
                        left -= 1.0 / 60.0;
                    }
                    tries += 1;
                    if rider.mode == Mode::Slide && rider.spot.x * side > course.frame(rider.spot).half_width() - 1.0 {
                        stuck += 1;
                        println!("level {level}: lane {lane} of {:.0} m at {s} to {side} ends at {:?} of {:.1}", l.len(), rider.spot, course.frame(rider.spot).half_width());
                    }
                }
            }
        }
        println!("level {level}: {stuck} of {tries} stuck");
        assert!(stuck * 40 < tries, "level {level}: {stuck} of {tries} stuck");
    }
}

// A jump that starts near the end of a lane goes on over the next one, or off the ramp
#[test]
fn rim_jumps_never_jerk() {
    for level in 1..=10 {
        let course = generate(level);
        for side in [-1.0, 1.0] {
            let mut rider = Rider::new(&course, Spot { lane: 0, s: 4.0, x: 0.0 });
            rider.player = true;
            let (mut fx, mut clock) = (Fx::default(), 0.0);
            while !rider.mode.past() && clock < 200.0 {
                let (before, was) = (rider.pos, rider.mode);
                rider.step(&course, Input { axis: side, drag: 0.0 }, 1.0 / 60.0, &mut fx);
                clock += 1.0 / 60.0;
                let went = rider.pos.distance(before);
                assert!(went < 1.6, "level {level} to {side}: {went:.1} m in a step at {:?}, {was:?} to {:?}", rider.spot, rider.mode);
            }
            assert!(rider.mode.past(), "level {level} to {side}: stuck at {:?} in {:?}", rider.spot, rider.mode);
        }
    }
}
