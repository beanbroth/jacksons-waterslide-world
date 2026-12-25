use super::rig::{Part, Parts, Pose};
use crate::core::wave;
use glam::{Affine3A, Quat, Vec3};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Idle,
    // Head first on the stomach down the slide
    Belly,
    // Sitting up in a rubber ring, as the slow riders do
    Ring,
    // Off a ramp: a loose ragdoll that flaps
    Fly,
    // Knocked over on the slide
    Tumble,
    // Floating upright in the pool
    Float,
    Wave,
    Cheer,
    Dance,
    // Turning to look at a new outfit
    Admire,
}

// What moves a character this frame. `root` is the torso's middle, facing +z, with no scale
#[derive(Clone, Copy)]
pub struct Drive {
    pub act: Act,
    pub root: Affine3A,
    pub velocity: Vec3,
    // How hard it steers, -1 left to 1 right
    pub steer: f32,
    // A point on the surface under it and that surface's normal, for limbs that touch it
    pub ground: Vec3,
    pub up: Vec3,
}

pub struct Puppet {
    clock: f32,
    parts: Parts,
}

impl Puppet {
    // `seed` sets apart characters that do the same thing
    pub fn new(seed: u32) -> Self {
        Self { clock: seed as f32 * 0.37, parts: Pose::default().solve(Affine3A::IDENTITY) }
    }

    // Jump to a pose with no motion carried over, after a teleport
    pub fn place(&mut self, drive: &Drive) {
        self.step(drive, 0.0);
    }

    // A sideways knock, in metres a second
    pub fn hit(&mut self, _push: Vec3) {}

    pub fn step(&mut self, drive: &Drive, dt: f32) {
        self.clock += dt;
        let mut pose = Pose::default();
        let sway = wave(self.clock * 0.16) * 0.1;
        pose.joints[Part::RightArm as usize] = Quat::from_rotation_x(sway);
        pose.joints[Part::LeftArm as usize] = Quat::from_rotation_x(-sway);
        let mut root = drive.root;
        if drive.act == Act::Belly {
            root = root * Affine3A::from_quat(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
            pose.joints[Part::RightArm as usize] = Quat::from_rotation_z(-2.8);
            pose.joints[Part::LeftArm as usize] = Quat::from_rotation_z(2.8);
            pose.joints[Part::Head as usize] = Quat::from_rotation_x(-0.7);
        }
        self.parts = pose.solve(root);
    }

    pub fn parts(&self) -> &Parts {
        &self.parts
    }
}
