use super::stance::{Cue, LEFT, RIGHT, STAGE, Stance, hop};
use crate::core::{ramp, wave};
use glam::Vec3;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fidget {
    Look,
    Scratch,
    Stretch,
    Hop,
    Hands,
    Rock,
    Tap,
    Kick,
}

pub const FIDGETS: [Fidget; 8] =
    [Fidget::Look, Fidget::Scratch, Fidget::Stretch, Fidget::Hop, Fidget::Hands, Fidget::Rock, Fidget::Tap, Fidget::Kick];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Greeting {
    OneHand,
    BothHands,
}

pub const GREETINGS: [Greeting; 3] = [Greeting::OneHand, Greeting::BothHands, Greeting::OneHand];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Joy {
    StarJumps,
    Fist,
    Pumps,
}

pub const JOYS: [Joy; 3] = [Joy::StarJumps, Joy::Fist, Joy::Pumps];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pose {
    TaDa,
    Hero,
    Archer,
}

pub const POSES: [Pose; 3] = [Pose::TaDa, Pose::Hero, Pose::Archer];

// The greeting: its wave repeats this often, and the seconds each part of it starts at
pub const WAVE_SECONDS: f32 = 4.0 / 3.0;
const BOTH: f32 = 3.2;
const CROUCH: f32 = 4.8;
const LEAP: f32 = 5.06;
pub const LANDED: f32 = LEAP + 0.78;
const AT_YOU: f32 = LANDED + 0.22;
const BOW: f32 = AT_YOU + 1.5;
const AGAIN: f32 = BOW + 1.15;

// An idle ends with one
const FIDGET_SECONDS: f32 = 2.4;

pub fn stand(cue: &Cue) -> Stance {
    let mut s = Stance::new(STAGE);
    let c = cue.clock;
    let breath = wave(c * 0.27);
    let weight = (2.5 * wave(c * 0.08)).clamp(-1.0, 1.0);
    let sway = 0.1 * wave(c * 0.17);
    s.shift.x = 0.13 * weight;
    s.body = Vec3::new(0.015 * breath, 0.07 * wave(c * 0.05), -0.035 * weight);
    s.head = Vec3::new(0.03 * breath, 0.14 * wave(c * 0.07 + 0.2), 0.05 * weight);
    s.arms = [Vec3::new(sway, 0.05 + 0.02 * breath, 0.0), Vec3::new(-sway, 0.05 + 0.02 * breath, 0.0)];
    s.squash = 1.0 + 0.012 * breath;
    s
}

pub fn idle(cue: &Cue) -> Stance {
    let mut s = stand(cue);
    let t = cue.t - (cue.length - FIDGET_SECONDS);
    if t < 0.0 {
        return s;
    }
    let side = cue.side;
    let (hand, other) = cue.hands();
    let out = |angle: f32| [Vec3::new(0.0, angle, 0.0); 2];
    match FIDGETS[cue.pick % FIDGETS.len()] {
        Fidget::Look => {
            let way = if t < 0.9 { side } else if t < 1.9 { -side } else { 0.0 };
            s.head = Vec3::new(-0.08, 0.95 * way, 0.0);
            s.body.y += 0.28 * way;
        }
        Fidget::Scratch if t < 2.0 => {
            s.arms[hand] = Vec3::new(2.95, -0.12 + 0.12 * wave(t * 4.5), 0.0);
            s.arms[other] = Vec3::new(-0.15, 0.12, 0.0);
            s.head = Vec3::new(0.12, -0.25 * side, 0.2 * side);
            s.body.z += 0.06 * side;
        }
        Fidget::Stretch if t < 0.25 => {
            s.arms = out(0.35);
            s.body.x = 0.14;
            s.squash = 0.95;
        }
        Fidget::Stretch if t < 1.8 => {
            s.arms = out(2.75 + 0.03 * wave(t * 7.0));
            s.body.x = -0.16;
            s.head.x = -0.4;
            s.squash = 1.055;
        }
        Fidget::Hop => {
            let up = hop(t, 0.2, 0.4, 0.8) + hop(t, 0.8, 0.4, 0.8);
            s.shift.y = up;
            s.arms = out(0.15 + 1.1 * up);
            s.legs = out(0.25 * up);
            s.squash = if t < 0.2 || (0.6..0.8).contains(&t) { 0.92 } else { 1.0 + 0.05 * up };
        }
        Fidget::Hands if t < 2.1 => {
            let near = if t < 1.1 { hand } else { other };
            let roll = if (t * 2.0) as usize % 2 == 0 { 0.0 } else { 1.2 };
            s.arms = [Vec3::new(1.05, 0.0, roll); 2];
            s.arms[near].x = 1.35;
            s.head = Vec3::new(0.45, if near == LEFT { 0.4 } else { -0.4 }, 0.0);
            s.body.x = 0.05;
        }
        Fidget::Rock => {
            let rock = wave(t * 0.85);
            s.body.x = 0.14 * rock;
            s.shift.z = 0.2 * rock;
            s.arms = [Vec3::new(-0.45, 0.02, 0.0); 2];
            s.head = Vec3::new(-0.3, 0.3 * side, 0.12 * side);
        }
        Fidget::Tap if t < 2.1 => {
            s.legs[hand] = Vec3::new(0.1 + 0.28 * wave(t * 2.2).max(0.0), 0.16, 0.0);
            s.arms = out(0.42);
            s.shift.x = -0.2 * side;
            s.head = Vec3::new(0.1, 0.35 * side, 0.12 * side);
        }
        Fidget::Kick => {
            let swing = if t < 0.3 { -0.6 } else if t < 0.75 { 1.25 } else { 0.0 };
            s.legs[hand].x = swing;
            s.arms[hand].x = -0.8 * swing;
            s.arms[other].x = 0.8 * swing;
            s.body.x = -0.1 * swing;
            s.shift.x = -0.2 * side;
        }
        _ => {}
    }
    s
}

pub fn greet(cue: &Cue) -> Stance {
    let mut s = stand(cue);
    let (t, side) = (cue.t, cue.side);
    let (hand, other) = cue.hands();
    if t < 0.14 {
        s.arms[hand] = Vec3::new(-0.5, 0.15, 0.0);
        s.body.z = side * -0.1;
        s.squash = 0.94;
    } else if t < cue.length - 0.45 {
        let shake = 2.5 + 0.42 * wave((t - 0.14) * 2.5);
        let lean = 0.13 * side;
        s.arms[hand] = Vec3::new(0.12, shake, 0.0);
        s.arms[other] = Vec3::new(0.0, 0.32 + 0.08 * wave(t * 1.25), 0.0);
        s.shift.x = 0.22 * side;
        s.shift.y = hop(t, 0.14, 0.34, 0.6);
        s.body.z = lean;
        s.head = Vec3::new(-0.08, 0.1 * side, -0.16 * side);
        if GREETINGS[cue.pick % GREETINGS.len()] == Greeting::BothHands {
            s.arms[other] = Vec3::new(0.12, shake, 0.0);
            s.shift = Vec3::new(0.25 * wave(t * 1.25), hop(t % 0.8, 0.14, 0.34, 0.5), 0.0);
            s.body.z = -0.1 * wave(t * 1.25);
        }
    }
    s
}

pub fn cheer(cue: &Cue) -> Stance {
    let mut s = stand(cue);
    let (t, side) = (cue.t, cue.side);
    let (hand, other) = cue.hands();
    match JOYS[cue.pick % JOYS.len()] {
        Joy::StarJumps => {
            let u = if t < 1.6 { t % 0.8 } else { 0.8 };
            if u < 0.16 {
                s.arms = [Vec3::new(-0.7, 0.35, 0.0); 2];
                s.body.x = 0.16;
                s.squash = 0.88;
            } else {
                let up = hop(u, 0.16, 0.46, 1.3);
                s.shift.y = up;
                s.arms = [Vec3::new(0.1, 2.5 + 0.12 * wave(t * 3.2), 0.0); 2];
                s.legs = [Vec3::new(0.0, 0.12 + 0.35 * up, 0.0); 2];
                s.body.x = -0.1;
                s.head.x = -0.3;
                s.squash = 1.0 + 0.05 * up;
            }
        }
        Joy::Fist => {
            let pump = wave(t * 2.0);
            s.arms[hand] = if t < 0.16 { Vec3::new(-0.6, 0.1, 0.0) } else { Vec3::new(2.75 + 0.45 * pump, 0.1, 0.0) };
            s.arms[other] = Vec3::new(-0.2 * pump, 0.55, 0.0);
            s.shift.y = 0.35 * pump.max(0.0);
            s.legs[other] = Vec3::new(0.0, 0.2, 0.0);
            s.body = Vec3::new(-0.06, -0.3 * side, -0.08 * side);
            s.head = Vec3::new(-0.28, 0.25 * side, 0.0);
        }
        Joy::Pumps => {
            let pump = wave(t * 1.8);
            s.arms[hand] = Vec3::new(0.1, 2.45 + 0.4 * pump, 0.0);
            s.arms[other] = Vec3::new(0.1, 2.45 - 0.4 * pump, 0.0);
            s.shift = Vec3::new(0.2 * pump, 0.3 * wave(t * 3.6).max(0.0), 0.0);
            s.legs = [Vec3::new(0.0, 0.16, 0.0); 2];
            s.body.z = 0.1 * pump;
            s.head = Vec3::new(-0.2, 0.0, 0.14 * pump);
        }
    }
    s
}

pub fn admire(cue: &Cue) -> Stance {
    let mut s = stand(cue);
    let (t, side) = (cue.t, cue.side);
    let (hand, other) = cue.hands();
    if t < 0.45 {
        s.arms = [Vec3::new(0.25, 0.65, 0.0); 2];
        s.head = Vec3::new(0.6, if t < 0.24 { 0.4 } else { -0.4 } * side, 0.0);
        s.body = Vec3::new(0.1, 0.25 * side, 0.0);
        return s;
    }
    let spin = ((t - 0.45) / 0.5).min(1.0);
    if spin < 1.0 {
        s.body.y = TAU * spin * side;
        s.shift.y = hop(t, 0.45, 0.42, 0.55);
        s.arms = [Vec3::new(0.0, 1.35, 0.0); 2];
        s.legs[hand].y = 0.25;
        return s;
    }
    let hold = 0.03 * wave(t * 1.1);
    match POSES[cue.pick % POSES.len()] {
        Pose::TaDa => {
            s.arms = [Vec3::new(0.2, 2.15 + hold, 0.0); 2];
            s.body.x = -0.12;
            s.head.x = -0.15;
            s.legs[other] = Vec3::new(0.35, 0.2, 0.0);
        }
        Pose::Hero => {
            s.arms[hand] = Vec3::new(2.95 + hold, 0.05, 0.0);
            s.arms[other] = Vec3::new(-0.1, 0.6, 0.0);
            s.legs = [Vec3::new(0.0, 0.24, 0.0); 2];
            s.body = Vec3::new(-0.06, -0.35 * side, 0.0);
            s.head = Vec3::new(-0.3, 0.35 * side, 0.0);
        }
        Pose::Archer => {
            s.arms[hand] = Vec3::new(0.0, 2.2 + hold, 0.0);
            s.arms[other] = Vec3::new(0.0, 1.0 - hold, 0.0);
            s.shift.x = -0.35 * side;
            s.legs = [Vec3::new(0.0, 0.22, 0.0); 2];
            s.body.z = 0.2 * side;
            s.head = Vec3::new(-0.15, 0.5 * side, 0.0);
        }
    }
    s
}

pub fn hail(cue: &Cue) -> Stance {
    let mut s = stand(cue);
    let c = cue.clock;
    let (swing, bounce) = (wave(c * 1.5), (c * 1.5).fract());
    s.arms[LEFT] = Vec3::new(0.12, 2.5 + 0.5 * swing, 0.0);
    s.arms[RIGHT] = Vec3::new(0.0, 0.5 + 0.12 * wave(c * 0.75), 0.0);
    s.shift = Vec3::new(0.16 + 0.08 * swing, hop(bounce, 0.1, 0.6, 0.32), 0.0);
    s.legs = [Vec3::new(0.0, 0.14, 0.0); 2];
    s.body = Vec3::new(-0.04, 0.0, 0.1 + 0.07 * swing);
    s.head = Vec3::new(-0.1, 0.0, -0.14 - 0.08 * swing);
    s.squash = if bounce < 0.1 { 0.95 } else { 1.0 };
    s
}

pub fn point(cue: &Cue) -> Stance {
    let mut s = stand(cue);
    let c = cue.clock;
    let jab = wave(c * 1.6);
    s.arms[RIGHT] = Vec3::new(0.75, 0.95 + 0.16 * jab, 0.0);
    s.arms[LEFT] = Vec3::new(-0.15, 0.4, 0.0);
    s.shift = Vec3::new(-0.1, 0.12 * wave(c * 0.8).max(0.0), 0.15 + 0.12 * jab);
    s.legs[RIGHT] = Vec3::new(0.12, 0.12, 0.0);
    s.legs[LEFT] = Vec3::new(-0.1, 0.16, 0.0);
    s.body = Vec3::new(0.1 + 0.04 * jab, 0.12, -0.05);
    s.head = Vec3::new(0.02, -0.1, 0.14 * wave(c * 0.4));
    s
}

// One big arm, with a bounce on every other swing. Every part of it repeats within WAVE_SECONDS
fn wave_hello(t: f32) -> Stance {
    let mut s = Stance::new(STAGE);
    let turn = t / WAVE_SECONDS;
    let (swing, sway) = (wave(turn * 2.0), wave(turn));
    let up = hop((t / WAVE_SECONDS).rem_euclid(1.0), 0.06, 0.36, 0.5);
    s.arms[LEFT] = Vec3::new(0.12, 2.5 + 0.5 * swing, 0.0);
    s.arms[RIGHT] = Vec3::new(0.12 * sway, 0.42 + 0.16 * sway + 0.5 * up, 0.0);
    s.legs = [Vec3::new(0.0, 0.12 + 0.2 * up, 0.0); 2];
    s.shift = Vec3::new(0.14 + 0.14 * sway, up, 0.0);
    s.body = Vec3::new(-0.04, 0.08 * sway, 0.08 + 0.08 * swing);
    s.head = Vec3::new(-0.1 + 0.05 * sway, 0.12 * sway, -0.12 - 0.12 * swing);
    s.squash = if up > 0.0 { 1.0 + 0.05 * up } else { 0.99 + 0.02 * sway };
    s
}

pub fn welcome(cue: &Cue) -> Stance {
    let t = cue.t;
    let mut s = wave_hello(t);
    if !(BOTH..AGAIN).contains(&t) {
        return s;
    }
    s = Stance::new(STAGE);
    if t < CROUCH {
        // Side to side with both arms up
        let beat = (t - BOTH) / 0.4;
        let (side, up) = (wave(beat * 0.25 + 0.08), hop(beat.fract(), 0.1, 0.8, 0.42));
        s.arms = [Vec3::new(0.12, 2.6 - 0.35 * side, 0.0), Vec3::new(0.12, 2.6 + 0.35 * side, 0.0)];
        s.legs = [Vec3::new(0.0, 0.16, 0.0); 2];
        s.shift = Vec3::new(0.45 * side, up, 0.0);
        s.body = Vec3::new(-0.06, 0.0, -0.16 * side);
        s.head = Vec3::new(-0.14, 0.0, 0.2 * side);
        s.squash = 0.97 + 0.12 * up;
    } else if t < LEAP {
        s.arms = [Vec3::new(-0.8, 0.45, 0.0); 2];
        s.body.x = 0.24;
        s.head.x = -0.2;
        s.squash = 0.82;
    } else if t < LANDED {
        // A star jump with a whole turn in it
        let up = hop(t, LEAP, LANDED - LEAP, 1.7);
        s.shift.y = up;
        s.body.y = TAU * ramp(LEAP, LANDED - 0.12, t);
        s.arms = [Vec3::new(0.0, 2.35, 0.0); 2];
        s.legs = [Vec3::new(0.0, 0.2 + 0.27 * up, 0.0); 2];
        s.head.x = -0.2;
        s.squash = 1.08;
    } else if t < AT_YOU {
        s.arms = [Vec3::new(0.3, 0.9, 0.0); 2];
        s.legs = [Vec3::new(0.0, 0.26, 0.0); 2];
        s.body.x = 0.16;
        s.squash = 0.82;
    } else if t < BOW {
        // Both hands at whoever is watching
        let jab = wave((t - AT_YOU) * 2.0).max(0.0);
        s.arms = [Vec3::new(1.05 + 0.4 * jab, 0.3, 0.0); 2];
        s.legs = [Vec3::new(0.0, 0.2, 0.0), Vec3::new(0.3, 0.16, 0.0)];
        s.shift = Vec3::new(-0.12, 0.22 * jab, 0.1 + 0.2 * jab);
        s.body = Vec3::new(-0.12 + 0.12 * jab, 0.12, 0.06);
        s.head = Vec3::new(-0.06, -0.1, 0.2);
    } else {
        // Down slowly enough to be read as a bow, then up with a spring
        let down = ramp(BOW, BOW + 0.3, t) * (1.0 - ramp(BOW + 0.8, AGAIN, t));
        s.arms[RIGHT] = Vec3::new(0.9 * down, -0.35 * down, 0.9 * down);
        s.arms[LEFT] = Vec3::new(-0.5 * down, 0.5 + 0.7 * down, 0.0);
        s.legs[LEFT] = Vec3::new(-0.3 * down, 0.12, 0.0);
        s.body = Vec3::new(0.8 * down, 0.0, 0.0);
        s.head = Vec3::new(0.35 * down, 0.0, 0.0);
    }
    s
}
