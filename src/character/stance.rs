use super::puppet::Act;
use super::rig::PARTS;
use super::{dances, emotes, falls, moves};
use crate::core::Tune;
use glam::{Quat, Vec3};

pub const RIGHT: usize = 0;
pub const LEFT: usize = 1;

// What carries the body
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Floor {
    // Nothing: it stays on the root
    Air,
    // Any part of it, lying on the slide
    Slide,
    // Its soles
    Feet,
    // A rubber ring: it stays on the root and only its limbs mind the slide
    Ring,
}

impl Floor {
    // How firmly it holds the body, 0 to 1
    pub fn grip(self) -> f32 {
        matches!(self, Self::Slide | Self::Feet) as u32 as f32
    }
}

#[derive(Clone, Copy)]
pub struct Feel {
    pub floor: Floor,
    pub body: Tune,
    pub head: Tune,
    pub limbs: Tune,
    pub shift: Tune,
    // How hard the air drags the limbs back
    pub wind: f32,
}

pub const STAGE: Feel = Feel {
    floor: Floor::Feet,
    body: Tune::new(3.6, 0.5),
    head: Tune::new(3.2, 0.5),
    limbs: Tune::new(4.2, 0.42),
    shift: Tune::new(6.5, 0.7),
    wind: 0.0,
};

// Where an act wants every part, as angles in radians. Pairs are right then left
#[derive(Clone, Copy)]
pub struct Stance {
    pub feel: Feel,
    // Studs. y is a hop when something carries the body
    pub shift: Vec3,
    // Lean forward, turn left, bank right
    pub body: Vec3,
    // Nod down, turn left, tilt right
    pub head: Vec3,
    // Forward, out to the side, twist
    pub arms: [Vec3; 2],
    pub legs: [Vec3; 2],
    pub squash: f32,
}

impl Stance {
    pub fn new(feel: Feel) -> Self {
        Self {
            feel,
            shift: Vec3::ZERO,
            body: Vec3::ZERO,
            head: Vec3::ZERO,
            arms: [Vec3::ZERO; 2],
            legs: [Vec3::ZERO; 2],
            squash: 1.0,
        }
    }

    pub fn torso(&self) -> Quat {
        let [lean, turn, bank] = self.body.to_array();
        Quat::from_rotation_y(turn) * Quat::from_rotation_z(bank) * Quat::from_rotation_x(lean)
    }

    // In `Part` order, the torso left alone
    pub fn joints(&self) -> [Quat; PARTS] {
        let [nod, turn, tilt] = self.head.to_array();
        let head = Quat::from_rotation_y(turn) * Quat::from_rotation_x(nod) * Quat::from_rotation_z(tilt);
        let limb = |angles: Vec3, side: f32| {
            Quat::from_rotation_x(-angles.x) * Quat::from_rotation_z(side * angles.y) * Quat::from_rotation_y(side * angles.z)
        };
        let ([ra, la], [rl, ll]) = (self.arms, self.legs);
        [Quat::IDENTITY, head, limb(ra, -1.0), limb(la, 1.0), limb(rl, -1.0), limb(ll, 1.0)]
    }
}

#[derive(Clone, Copy)]
pub struct Cue {
    // Runs on through every act, and starts somewhere else for each puppet
    pub clock: f32,
    // The variation on now, seconds into it and how long it lasts
    pub pick: usize,
    pub t: f32,
    pub length: f32,
    // -1 or 1, for anything with a handedness
    pub side: f32,
    pub speed: f32,
    pub steer: f32,
    // Seconds of splat left after a landing
    pub splat: f32,
}

impl Cue {
    // The arm or leg on the side this variation favours, then the other
    pub fn hands(&self) -> (usize, usize) {
        if self.side < 0.0 { (RIGHT, LEFT) } else { (LEFT, RIGHT) }
    }
}

// How many variations an act has and the shortest and longest each one plays
pub fn variety(act: Act) -> (usize, f32, f32) {
    match act {
        Act::Idle => (emotes::FIDGETS.len(), 4.0, 8.0),
        Act::Belly => (moves::GLIDES.len(), 1.6, 3.6),
        Act::Ring => (moves::LOUNGES.len(), 2.4, 5.0),
        Act::Fly => (moves::FLAILS.len(), 0.7, 1.3),
        Act::Tumble => (moves::TUMBLES.len(), 9.0, 9.0),
        Act::Float => (moves::SWIMS.len(), 2.0, 4.0),
        Act::Wave => (emotes::GREETINGS.len(), 2.5, 3.4),
        Act::Cheer => (emotes::JOYS.len(), 2.4, 3.4),
        Act::Dance => (dances::DANCES.len(), 4.0, 4.0),
        Act::Admire => (emotes::POSES.len(), 2.8, 2.8),
        // Each goes by the clock and never varies
        Act::Hail | Act::Point => (2, 9.0, 9.0),
        Act::Welcome => (2, 60.0, 60.0),
        Act::Trick => (moves::TRICKS.len(), 9.0, 9.0),
        Act::Soar => (moves::HEROES.len(), 1.6, 2.8),
        Act::Flop => (falls::FLOPS.len(), 0.8, 1.6),
        Act::Sprawl => (falls::HEAPS.len(), 9.0, 9.0),
        Act::Dizzy => (falls::WOOZIES.len(), 2.5, 4.0),
    }
}

pub fn hop(t: f32, start: f32, length: f32, height: f32) -> f32 {
    let u = ((t - start) / length).clamp(0.0, 1.0);
    height * 4.0 * u * (1.0 - u)
}
