use super::*;
use crate::course::{Course, Spot, generate};
use crate::events::Event;
use crate::fx::Fx;
use crate::game::SUBSTEP;
use crate::props::Stars;
use crate::render::Meshes;

// Rides to the first moment `now` says to put the wings on, then watches the flight through the camera. Says how long it
// took, how fast it went on the whole, which mode it left and how much slide was left to it
fn flight(course: &Course, axis: f32, aspect: f32, now: impl Fn(&Rider) -> bool) -> Option<(f32, f32, Mode, f32)> {
    let mut rider = Rider::new(course, Spot { lane: 0, s: 4.0, x: 0.0 });
    rider.player = true;
    let (mut fx, mut camera) = (Fx::default(), Camera::default());
    let input = Input { axis, drag: 0.0 };
    while !(now(&rider) && rider.can_soar(course)) {
        rider.step(course, input, SUBSTEP, &mut fx);
        camera.follow(course, &rider, aspect, 0.0, &Default::default(), SUBSTEP);
        if rider.mode.past() {
            return None;
        }
    }
    let (from, room) = (rider.mode, course.length - rider.distance(course));
    rider.soar(course, &mut fx);
    let (mut time, mut gone, mut eye) = (0.0, 0.0, None);
    while rider.mode == Mode::Soar {
        let last = rider.pos;
        rider.step(course, input, SUBSTEP, &mut fx);
        (time, gone) = (time + SUBSTEP, gone + rider.pos.distance(last));
        let at = camera.follow(course, &rider, aspect, 0.0, &Default::default(), SUBSTEP).eye;
        let what = format!("level {} at {aspect} from {from:?}, {:?}", course.level, rider.spot);
        let most = if course.loops.iter().any(|l| l.keeps(rider.spot.lane, rider.spot.s)) { 42.0 } else { 23.0 };
        assert!(at.distance(rider.pos) < most, "{what}: the eye is {:.1} m away", at.distance(rider.pos));
        let moved = eye.map_or(0.0, |e: glam::Vec3| e.distance(at));
        assert!(moved < 90.0 * SUBSTEP, "{what}: the eye moved {:.1} m/s", moved / SUBSTEP);
        eye = Some(at);
    }
    assert!(rider.soar == 0.0 && rider.wings.is_none());
    Some((time, gone / time, from, room))
}

#[test]
fn wings_carry_riders_fast_from_anywhere() {
    let mut left = [0; 4];
    for course in (1..=30).map(generate::generate) {
        for (axis, aspect) in [(0.0, 1.78), (1.0, 0.46), (-1.0, 0.46)] {
            let fork = |r: &Rider| course.lanes[r.spot.lane].exits.len() > 1 && course.lanes[r.spot.lane].len() - r.spot.s < 60.0;
            let ramp = |r: &Rider| course.lanes[r.spot.lane].jump && course.lanes[r.spot.lane].len() - r.spot.s < 12.0;
            let late = |r: &Rider| course.length - r.distance(&course) < 150.0;
            let rules: [&dyn Fn(&Rider) -> bool; 7] = [
                &|r| r.spot.s > 60.0,
                &|r| r.mode == Mode::Fly && r.flight.is_some_and(|f| f.share() > 0.1),
                &|r| r.mode == Mode::Fly && r.flight.is_some_and(|f| f.share() > 0.8),
                &|r| r.mode == Mode::Rim,
                &fork,
                &ramp,
                &late,
            ];
            for (i, now) in rules.iter().enumerate() {
                let Some((time, pace, from, room)) = flight(&course, axis, aspect, now) else { continue };
                left[from as usize] += 1;
                let cruise = pace / super::rider::CRUISE;
                // The end of the slide may cut it short
                let whole = room > 360.0;
                let least = if whole { 5.9 } else { 2.0 };
                assert!((least..if course.loops.is_empty() { 9.5 } else { 11.5 }).contains(&time), "level {} rule {i}: flew for {time:.1} s", course.level);
                assert!((1.2..2.2).contains(&cruise) && (!whole || cruise > if course.loops.is_empty() { 1.6 } else { 1.2 }), "level {} rule {i}: {cruise:.2} of cruise", course.level);
            }
        }
    }
    println!("flights that left from sliding, flying, the pool and the rim: {left:?}");
    assert!(left[0] > 50 && left[1] > 50 && left[3] > 0);
}

// The autopilot has them by the middle of the run, more or less
#[test]
fn a_fair_rider_earns_the_wings() {
    let mut meshes = Meshes::default();
    let mut stars = Stars::new(&mut meshes);
    let mut with = 0;
    for course in (1..=30).map(generate::generate) {
        let Some(target) = course.wings else { continue };
        with += 1;
        let mut fx = Fx::default();
        let mut hand = Pilot::new(course.level as u64, 1.2, 1.0);
        let mut rider = Rider::new(&course, Spot { lane: 0, s: 4.0, x: 0.0 });
        stars.reset(&course);
        while stars.count < target && !rider.mode.past() {
            let input = hand.steer(&course, &rider, &[], SUBSTEP);
            rider.step(&course, input, SUBSTEP, &mut fx);
            stars.step(rider.pos, false, SUBSTEP, &mut fx);
        }
        let at = rider.progress(&course);
        println!("level {}: {target} of {} stars at {at:.2}", course.level, course.stars.len());
        assert!((0.15..0.75).contains(&at), "level {}: {target} stars at {at:.2}", course.level);
    }
    assert!(with == 10 && generate::generate(1).wings.is_some());
}

#[test]
fn the_page_hears_of_a_flight_once() {
    let course = generate::generate(1);
    let mut rider = Rider::new(&course, Spot { lane: 0, s: 60.0, x: 0.0 });
    rider.player = true;
    let mut fx = Fx::default();
    rider.soar(&course, &mut fx);
    assert!(!rider.can_soar(&course));
    while rider.mode == Mode::Soar {
        rider.step(&course, Input::default(), SUBSTEP, &mut fx);
    }
    let heard = |event: Event| fx.events.floats.chunks(crate::events::EVENT_FLOATS).filter(|e| e[0] == event as u32 as f32).count();
    assert_eq!((heard(Event::Soar), heard(Event::Land)), (1, 1));
}
