use crate::core::{SpringVec3, Tune};
use glam::{Quat, Vec3};

// A spring for a direction to face: chases a rotation the short way round and carries its spin along
#[derive(Clone, Copy)]
pub struct Swivel {
    pub turn: Quat,
    pub spin: Vec3,
}

impl Swivel {
    pub fn at(turn: Quat) -> Self {
        Self { turn, spin: Vec3::ZERO }
    }

    pub fn step(&mut self, target: Quat, tune: Tune, dt: f32) -> Quat {
        let mut off = self.turn * target.conjugate();
        if off.w < 0.0 {
            off = -off;
        }
        let mut spring = SpringVec3 { value: off.to_scaled_axis(), speed: self.spin };
        spring.step(Vec3::ZERO, tune, dt);
        self.spin = spring.speed;
        self.turn = (Quat::from_scaled_axis(spring.value) * target).normalize();
        self.turn
    }
}
