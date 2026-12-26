use super::crowd::Crowd;
use super::{Camera, Input, Mode, Rider};
use crate::course::{Hole, Spot, generate};
use crate::fx::Fx;
use crate::game::SUBSTEP;
use crate::render::Meshes;
use glam::Vec3;

// Seconds from the mouth to the ground, for the player and for the last of the others
const QUICKEST: f32 = 9.0;
const SLOWEST: f32 = 16.0;
const LAST: f32 = 22.0;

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

// The eye goes down with the player and round to the restaurant without a jerk, and never loses sight of them
#[test]
fn the_camera_keeps_the_player_in_sight() {
    let (mut worst, mut widest, mut nearest) = ((0.0, 0.0, 0, 0.0), (0.0, 0.0, 0, 0.0), (f32::MAX, 0.0, 0, 0.0));
    for level in (2..=40).step_by(2) {
        let course = generate::generate(level);
        let hole = course.hole.as_ref().expect("even levels end in a hole");
        let lane = course.lanes.iter().position(|l| l.exits.is_empty()).unwrap_or(0);
        for (aspect, sway) in [(0.46, 0.0), (1.78, 0.0), (0.46, 1.0), (1.78, 1.0)] {
            let mut player = Rider::new(&course, Spot { lane, s: course.lanes[lane].len() - 30.0, x: 0.0 });
            player.player = true;
            let mut camera = Camera::default();
            camera.cut(&player);
            let mut fx = Fx::default();
            let (mut last, mut rest, mut time) = (None, 0.0, 0.0f32);
            while rest < 3.0 {
                time += SUBSTEP;
                player.step(&course, Input { axis: sway * (time * 2.0).sin(), drag: 0.0 }, SUBSTEP, &mut fx);
                fx.strikes.clear();
                let view = camera.follow(&course, &player, aspect, 0.0, &Default::default(), SUBSTEP);
                rest += if player.mode == Mode::Floor { SUBSTEP } else { 0.0 };
                let up = player.pos.y - hole.floor();
                let speed = last.replace(view.eye).map_or(0.0, |l: Vec3| l.distance(view.eye) / SUBSTEP);
                let seen = view.matrix(aspect).project_point3(player.pos);
                let off = seen.x.abs().max(seen.y.abs());
                let far = view.eye.distance(player.pos);
                if player.mode.past() {
                    nearest = if far < nearest.0 { (far, up, level, aspect) } else { nearest };
                    worst = if speed > worst.0 { (speed, up, level, aspect) } else { worst };
                    widest = if off > widest.0 { (off, up, level, aspect) } else { widest };
                }
            }
        }
    }
    println!("fastest eye {worst:?}, furthest from the middle {widest:?}, nearest {nearest:?}, as metres a second, share or metres, metres up, level, aspect");
    assert!(nearest.0 > 3.5, "the player fills the screen: {nearest:?}");
    assert!(worst.0 < 70.0, "the eye moves at {worst:?}");
    assert!(widest.0 < 0.9, "the player leaves the screen: {widest:?}");
}
