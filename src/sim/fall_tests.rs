use super::crowd::Crowd;
use super::{Input, Mode, Rider};
use crate::course::{Hole, Spot, generate};
use crate::fx::Fx;
use crate::render::Meshes;
use glam::Vec3;

// Seconds from the mouth to the ground, for the player and for the last of the others
const QUICKEST: f32 = 4.0;
const SLOWEST: f32 = 9.0;
const LAST: f32 = 14.0;

fn check(rider: &Rider, hole: &Hole, note: &str) {
    assert!(rider.pos.is_finite() && rider.vel.is_finite() && rider.face.turn.is_finite(), "{note}: {:?}", rider.pos);
    if rider.mode == Mode::Fall && rider.pos.y < hole.mouth.y - 2.0 {
        let (gap, _) = hole.wall(rider.pos);
        assert!(gap > 0.1, "{note}: {gap} m from the wall, {} m down", hole.mouth.y - rider.pos.y);
    }
    if rider.mode == Mode::Floor {
        assert!((rider.pos - hole.world(Vec3::ZERO)).with_y(0.0).length() < 12.0 && rider.pos.y >= hole.floor(), "{note}: {:?}", rider.pos);
    }
}

#[test]
fn everyone_falls_to_the_bottom() {
    let mut meshes = Meshes::default();
    let (mut longest, mut shortest, mut hits) = (0.0f32, f32::MAX, 0);
    for level in (2..=40).step_by(2) {
        for fps in [30.0, 60.0, 144.0] {
            let course = generate::generate(level);
            let hole = course.hole.as_ref().expect("even levels end in a hole");
            let lane = course.lanes.iter().position(|l| l.exits.is_empty()).unwrap_or(0);
            let mut player = Rider::new(&course, Spot { lane, s: course.lanes[lane].len() - 30.0, x: 0.0 });
            player.player = true;
            let mut crowd = Crowd::new(&mut meshes);
            crowd.reset(&course, &crate::character::Wardrobe::new(&mut Meshes::default()), None);
            crowd.huddle(&course, &player);
            let mut fx = Fx::default();
            let (mut time, mut fell, mut landed) = (0.0, None, None);
            let dt = 1.0 / fps;
            while time < 40.0 && !(landed.is_some() && crowd.riders().all(|(r, _)| r.mode == Mode::Floor)) {
                time += dt;
                let axis = if level % 4 == 0 { (time * 2.0f32).sin() } else { 0.0 };
                player.step(&course, Input { axis, drag: 0.0 }, dt, &mut fx);
                crowd.step(&course, &mut player, dt, &mut fx);
                hits += fx.strikes.len();
                fx.strikes.clear();
                if player.mode == Mode::Fall {
                    fell.get_or_insert(time);
                }
                if player.mode == Mode::Floor {
                    landed.get_or_insert(time);
                }
                check(&player, hole, &format!("level {level} at {fps}: player"));
                for (r, _) in crowd.riders() {
                    check(r, hole, &format!("level {level} at {fps}: other"));
                }
            }
            let (Some(fell), Some(landed)) = (fell, landed) else { panic!("level {level} at {fps}: never got down") };
            let took = landed - fell;
            println!("level {level} at {fps}: {took:.2} s, last {:.2} s", time - fell);
            longest = longest.max(took);
            shortest = shortest.min(took);
            assert!((QUICKEST..SLOWEST).contains(&took), "level {level} at {fps}: {took} s");
            assert!(time - fell < LAST, "level {level} at {fps}: the last was down after {} s", time - fell);
            assert!(player.progress(&course) > 0.99);
        }
    }
    println!("{shortest} to {longest} s, {hits} hits");
    assert!(hits > 60 * 3, "{hits}");
}
