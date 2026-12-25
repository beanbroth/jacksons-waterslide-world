use super::emotes::stand;
use super::stance::{Cue, LEFT, RIGHT, Stance, hop};
use crate::core::{ramp, wave};
use glam::Vec3;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dance {
    Hips,
    Sway,
    Disco,
    Lasso,
    Jacks,
    Robot,
}

pub const DANCES: [Dance; 6] = [Dance::Hips, Dance::Sway, Dance::Disco, Dance::Lasso, Dance::Jacks, Dance::Robot];

const BEATS_A_SECOND: f32 = 2.0;

pub fn dance(cue: &Cue) -> Stance {
    let mut s = stand(cue);
    let t = cue.t.max(0.0) * BEATS_A_SECOND;
    let beat = t as usize;
    let into = t.fract();
    let way = if beat % 2 == 0 { cue.side } else { -cue.side };
    s.squash = 1.0 - 0.05 * (1.0 - into * 2.5).max(0.0);

    match DANCES[cue.pick % DANCES.len()] {
        Dance::Hips => {
            let (lead, trail) = if way < 0.0 { (RIGHT, LEFT) } else { (LEFT, RIGHT) };
            let behind = if (beat / 2) % 2 == 0 { 0.55 } else { -0.55 };
            s.arms[lead] = Vec3::new(behind, 0.85, 0.0);
            s.arms[trail] = Vec3::new(-behind, -0.15, 0.0);
            s.shift.x = -0.42 * way;
            s.body = Vec3::new(0.05, 0.18 * way, 0.12 * way);
            s.head = Vec3::new(0.0, -0.15 * way, -0.12 * way);
        }
        Dance::Sway => {
            let sway = cue.side * wave(t * 0.25);
            s.arms[RIGHT] = Vec3::new(0.1, 2.55 - 0.45 * sway, 0.0);
            s.arms[LEFT] = Vec3::new(0.1, 2.55 + 0.45 * sway, 0.0);
            s.shift = Vec3::new(-0.45 * sway, hop(into, 0.0, 0.5, 0.18), 0.0);
            s.body.z = 0.16 * sway;
            s.head.z = 0.18 * sway;
            s.legs[if sway > 0.0 { LEFT } else { RIGHT }].y = 0.3 * sway.abs();
        }
        Dance::Disco => {
            let bar = if (beat / 4) % 2 == 0 { cue.side } else { -cue.side };
            let (hand, other) = if bar < 0.0 { (RIGHT, LEFT) } else { (LEFT, RIGHT) };
            let up = beat % 2 == 0;
            s.arms[hand] = if up { Vec3::new(0.15, 2.3, 0.0) } else { Vec3::new(0.75, -0.18, 0.0) };
            s.arms[other] = Vec3::new(-0.15, 0.5, 0.0);
            s.shift.x = if up { -0.35 } else { 0.25 } * bar;
            s.body = if up { Vec3::new(-0.05, -0.2 * bar, 0.14 * bar) } else { Vec3::new(0.1, 0.25 * -bar, -0.08 * bar) };
            s.head = if up { Vec3::new(-0.25, 0.5 * bar, 0.0) } else { Vec3::new(0.25, 0.0, 0.0) };
            s.legs[other].y = 0.24;
        }
        Dance::Lasso => {
            let (hand, other) = cue.hands();
            s.arms[hand] = Vec3::new(0.35 * wave(t + 0.25), 2.8 + 0.3 * wave(t), 0.0);
            s.arms[other] = Vec3::new(1.2 + 0.2 * wave(t), 0.0, 0.0);
            s.shift.y = hop(into, 0.1, 0.7, 0.5);
            s.legs[RIGHT].x = 0.5 * way;
            s.legs[LEFT].x = -0.5 * way;
            s.body = Vec3::new(0.08, 0.6 * wave(t / 8.0), 0.06 * way);
        }
        Dance::Jacks => {
            let open = beat % 2 == 0;
            let round = ramp(6.0, 8.0, t % 8.0);
            s.shift.y = hop(into, 0.05, 0.6, 0.55);
            s.arms = [Vec3::new(0.0, if open { 2.6 } else { 0.25 }, 0.0); 2];
            s.legs = [Vec3::new(0.0, if open { 0.45 } else { 0.02 }, 0.0); 2];
            s.body.y = TAU * round * cue.side;
        }
        Dance::Robot => {
            let (hand, other) = if way < 0.0 { (RIGHT, LEFT) } else { (LEFT, RIGHT) };
            s.arms[hand] = Vec3::new(1.57, 0.0, 0.0);
            s.arms[other] = Vec3::new(if beat % 4 < 2 { 0.0 } else { 3.05 }, 0.12, 0.0);
            s.body = Vec3::new(0.0, 0.4 * way, 0.0);
            s.head = Vec3::new(0.0, -0.7 * way, 0.0);
            s.legs[other].x = 0.3;
        }
    }
    s
}
