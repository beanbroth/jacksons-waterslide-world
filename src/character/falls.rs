use super::stance::{Cue, Feel, Floor, Stance};
use crate::core::{Tune, ramp, wave};
use glam::Vec3;
use std::f32::consts::FRAC_PI_2;

// So loose that knocks and the tumbling throw the limbs about, not the pose
const LIMP: Feel = Feel {
    floor: Floor::Air,
    body: Tune::new(5.0, 0.9),
    head: Tune::new(1.4, 0.16),
    limbs: Tune::new(1.0, 0.1),
    shift: Tune::new(2.4, 0.35),
    wind: 0.12,
};
const FLAT_OUT: Feel = Feel {
    floor: Floor::Slide,
    body: Tune::new(3.0, 0.55),
    head: Tune::new(2.2, 0.4),
    limbs: Tune::new(2.4, 0.35),
    shift: Tune::new(4.0, 0.5),
    wind: 0.0,
};
const WOOZY: Feel = Feel { body: Tune::new(1.6, 0.5), head: Tune::new(1.6, 0.35), limbs: Tune::new(2.2, 0.45), ..FLAT_OUT };

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Flop {
    Star,
    Run,
    Reach,
}

pub const FLOPS: [Flop; 3] = [Flop::Star, Flop::Run, Flop::Reach];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Heap {
    Pancake,
    OnTheBack,
    Rear,
}

pub const HEAPS: [Heap; 3] = [Heap::Pancake, Heap::OnTheBack, Heap::Rear];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Woozy {
    RubHead,
    HoldHead,
    Sway,
}

pub const WOOZIES: [Woozy; 3] = [Woozy::RubHead, Woozy::HoldHead, Woozy::Sway];

// Thrown about down the hole. The root does the tumbling
pub fn flop(cue: &Cue) -> Stance {
    let mut s = Stance::new(LIMP);
    let c = cue.clock;
    s.body = Vec3::new(FRAC_PI_2 - 0.2, 0.0, 0.0);
    s.head = Vec3::new(-0.3 + 0.4 * wave(c * 1.1), 0.5 * wave(c * 0.8), 0.0);
    match FLOPS[cue.pick % FLOPS.len()] {
        Flop::Star => {
            s.arms = [0.0, 0.3].map(|late| Vec3::new(0.2, 1.8 + 0.7 * wave(c * 1.5 - late), 0.0));
            s.legs = [0.0, 0.5].map(|late| Vec3::new(0.5 * wave(c * 1.3 - late), 0.7, 0.0));
        }
        Flop::Run => {
            s.arms = [0.0, 0.5].map(|half| Vec3::new(1.2 + 1.2 * wave(c * 2.0 + half), 0.6, 0.0));
            s.legs = [0.5, 0.0].map(|half| Vec3::new(1.1 * wave(c * 2.0 + half), 0.25, 0.0));
        }
        Flop::Reach => {
            s.arms = [0.0, 0.2].map(|late| Vec3::new(0.1, 2.7 + 0.4 * wave(c * 1.8 - late), 0.0));
            s.legs = [0.0, 0.5].map(|late| Vec3::new(0.4 * wave(c * 1.8 - late), 0.4, 0.0));
        }
    }
    s
}

// In a heap on the ground, with a leg that still twitches
pub fn sprawl(cue: &Cue) -> Stance {
    let mut s = Stance::new(FLAT_OUT);
    let c = cue.clock;
    let (hand, other) = cue.hands();
    let twitch = 0.3 * wave(c * 3.1).max(0.0) * wave(c * 0.7).max(0.0);
    let breath = 0.05 * wave(c * 0.6);
    match HEAPS[cue.pick % HEAPS.len()] {
        Heap::Pancake => {
            s.body = Vec3::new(FRAC_PI_2, 0.0, 0.0);
            s.head = Vec3::new(-0.2, 0.5 * cue.side, 0.0);
            s.arms = [Vec3::new(0.0, 1.9 + breath, 0.0); 2];
            s.legs = [Vec3::new(0.0, 0.7, 0.0); 2];
            s.legs[hand].x = -twitch;
        }
        Heap::OnTheBack => {
            s.body = Vec3::new(-FRAC_PI_2, 0.0, 0.0);
            s.head = Vec3::new(0.1, 0.5 * wave(c * 0.3), 0.0);
            s.arms = [Vec3::new(0.0, 1.7 + breath, 0.0); 2];
            s.legs = [Vec3::new(0.1, 0.6, 0.0); 2];
            s.legs[hand].x = 1.1 * ramp(0.9, 0.3, cue.t) + twitch;
        }
        // Face down with the seat in the air
        Heap::Rear => {
            s.body = Vec3::new(FRAC_PI_2 + 0.45, 0.0, 0.12 * cue.side);
            s.head = Vec3::new(-0.5, 0.3 * cue.side, 0.0);
            s.arms = [Vec3::new(0.2, 2.3 + breath, 0.0); 2];
            s.legs = [Vec3::new(0.9, 0.35, 0.0); 2];
            s.legs[other].x += twitch;
        }
    }
    s.squash = 0.92 + 0.08 * ramp(0.0, 0.4, cue.t);
    s
}

// Sitting on the ground, seeing stars
pub fn dizzy(cue: &Cue) -> Stance {
    let mut s = Stance::new(WOOZY);
    let c = cue.clock;
    let round = c * 0.55;
    let (hand, other) = cue.hands();
    s.body = Vec3::new(0.1 * wave(round), 0.0, 0.12 * wave(round + 0.25));
    s.head = Vec3::new(0.12 + 0.28 * wave(round + 0.1), 0.0, 0.32 * wave(round + 0.35));
    s.legs = [Vec3::new(1.75, 0.35, 0.0); 2];
    s.arms = [Vec3::new(-0.85, 0.3, 0.0); 2];
    match WOOZIES[cue.pick % WOOZIES.len()] {
        Woozy::RubHead => s.arms[hand] = Vec3::new(2.7 + 0.15 * wave(c * 1.8), 0.25, 0.0),
        Woozy::HoldHead => s.arms = [Vec3::new(2.6, 0.3 + 0.1 * wave(c * 0.9), 0.0); 2],
        Woozy::Sway => s.arms[other].y += 0.3 * wave(round).max(0.0),
    }
    s
}
