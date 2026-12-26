use super::*;
use crate::course::{Course, PropKind, PropSpot, Spot, StarSpot, generate::generate};
use crate::fx::Fx;
use crate::game::SUBSTEP;
use crate::props::Stars;
use crate::render::Meshes;

fn rows(course: &Course) -> Vec<Vec<StarSpot>> {
    let mut rows = vec![Vec::new(); course.stars.iter().map(|s| s.row + 1).max().unwrap_or(0)];
    course.stars.iter().for_each(|s| rows[s.row].push(*s));
    rows.retain(|r| !r.is_empty());
    rows
}

// Comes from 40 metres before the row and holds the steering towards its next star, as a player's eye does. Returns
// the stars caught and whether the row was whole
fn follow(course: &Course, row: &[StarSpot], x: f32, speed: f32) -> (u32, bool) {
    let mut stars = Stars::new(&mut Meshes::default());
    stars.reset(course);
    let first = row[0];
    // A row over a gap starts off the end of the lane before it
    let ramp = course.lanes.iter().position(|l| first.spot.s < 0.0 && l.exits.iter().any(|e| e.lane == first.spot.lane));
    let lane = ramp.unwrap_or(first.spot.lane);
    let s = (if ramp.is_some() { course.lanes[lane].len() } else { first.spot.s } - 40.0).max(3.0);
    let mut rider = Rider::new(course, Spot { lane, s, x: course.lanes[lane].stream(s).x + x });
    (rider.player, rider.speed) = (true, speed);
    let (mut fx, mut whole) = (Fx::default(), false);
    let end = course.distance(row[row.len() - 1].spot) + 20.0;
    while rider.distance(course) < end && !rider.mode.past() {
        let ahead = |s: &&StarSpot| (s.pos - rider.pos).dot(rider.along) > rider.speed * 0.12;
        let axis = row.iter().find(ahead).map_or(0.0, |s| {
            let aside = if rider.mode == Mode::Slide && s.spot.lane == rider.spot.lane { s.spot.x - rider.spot.x } else { (s.pos - rider.pos).dot(rider.across) };
            (aside * 0.8).clamp(-1.0, 1.0)
        });
        rider.step(course, Input { axis, drag: 0.0 }, SUBSTEP, &mut fx);
        whole |= stars.step(rider.pos, false, SUBSTEP, &mut fx);
    }
    (stars.count, whole)
}

#[test]
fn whole_rows_can_be_caught() {
    for level in 1..=20 {
        let mut course = generate(level);
        for row in rows(&course) {
            course.stars.clone_from(&row);
            for (x, speed) in [(0.0, 26.0), (-1.5, 30.0), (1.5, 24.0)] {
                let (caught, whole) = follow(&course, &row, x, speed);
                assert!(whole, "level {level} from {x} at {speed}: caught {caught} of the {} from {:?}", row.len(), row[0].spot);
            }
        }
    }
}

#[test]
fn rows_are_in_the_open() {
    for level in 1..=40 {
        let course = generate(level);
        for row in rows(&course) {
            let what = format!("level {level}, the {} stars from {:?}", row.len(), row[0].spot);
            assert!(row.len() >= 4, "{what} are too few");
            assert!(row.windows(2).all(|w| course.distance(w[0].spot) <= course.distance(w[1].spot)), "{what} are out of order");
            let hides = |p: &PropSpot, s: &StarSpot| s.spot.lane == p.spot.lane && (0.0..5.0).contains(&(s.spot.s - p.spot.s)) && (s.spot.x - p.spot.x).abs() < 1.0;
            let hidden = course.props.iter().any(|p| p.kind != PropKind::Balloon && row.iter().any(|s| hides(p, s)));
            assert!(!hidden, "{what} are behind a prop");
        }
    }
}

// The autopilot gets some whole rows in every race, and they are worth a little speed
#[test]
fn whole_rows_spur_the_rider() {
    for level in 1..=8 {
        let course = generate(level);
        let mut stars = Stars::new(&mut Meshes::default());
        stars.reset(&course);
        let mut hand = Pilot::new(level as u64, 1.2, 1.0);
        let mut rider = Rider::new(&course, Spot { lane: 0, s: 4.0, x: 0.0 });
        let (mut fx, mut whole) = (Fx::default(), 0);
        while !rider.mode.past() {
            let input = hand.steer(&course, &rider, &[], SUBSTEP);
            rider.step(&course, input, SUBSTEP, &mut fx);
            if stars.step(rider.pos, false, SUBSTEP, &mut fx) {
                let speed = rider.speed;
                rider.spur();
                assert!(rider.speed >= speed && rider.speed <= speed + 8.0 && (rider.speed <= 40.0 || speed > 40.0));
                whole += 1;
            }
        }
        println!("level {level}: {whole} of {} rows whole", rows(&course).len());
        assert!(whole >= 3, "level {level}: only {whole} whole rows");
    }
}
