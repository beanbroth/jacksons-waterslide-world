use super::rig::Parts;
use super::wardrobe::strip;
use crate::core::{Rgb, Spring, Tune, wave};
use crate::render::{Builder, MeshData, MeshId, Meshes, Paint, Queue};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::PI;

const FEATHERS: [Rgb; 2] = [Rgb::hex(0xffffff), Rgb::hex(0xffc42e)];
// Studs from the shoulder to the wrist
const ARM: f32 = 1.7;
const SHOULDER: Vec3 = Vec3::new(0.3, 0.62, -0.56);
// Beats a second, and radians the arm and the hand swing either way. The hand comes a share of a beat behind
const BEAT: f32 = 2.7;
const SWING: f32 = 0.62;
const WHIP: f32 = 0.5;
const LATE: f32 = 0.17;
// The first beats are the biggest
const EAGER: f32 = 0.45;
// How far they rise and lean back between beats, and how they fold away
const LIFTED: f32 = 0.22;
const SWEPT: f32 = -0.12;
// Their back edges hang down a little, so that they show from behind
const PITCHED: f32 = -0.42;
const SIZE: f32 = 1.2;
const FOLDED: f32 = 1.35;
// Metres the body bobs with each beat
const BOB: f32 = 0.09;
const SPROUT: Tune = Tune::new(2.4, 0.32);
const FOLD: Tune = Tune::new(3.2, 1.0);

// Wings that sprout from the back. Each is an arm and a hand of feathers along +x that looks the same from both sides
pub struct Wings {
    arm: MeshId,
    hand: MeshId,
    out: Spring,
    clock: f32,
}

// A feather hanging from a point on the bone, `lean` radians out from straight back
fn feather(b: &mut Builder, x: f32, lean: f32, size: Vec3) {
    let turn = Affine3A::from_rotation_z(lean);
    b.at(Affine3A::from_translation(Vec3::new(x, 0.0, 0.0)) * turn * Affine3A::from_translation(Vec3::NEG_Y * size.y * 0.5));
    b.block(size, 0.24, 2);
}

fn arm() -> MeshData {
    let mut b = Builder::new();
    b.paint(Paint::A.gloss(0.25));
    for i in 0..4 {
        let t = i as f32 / 3.0;
        feather(&mut b, 0.28 + 1.3 * t, 0.06, Vec3::new(0.52, 1.35 + 0.45 * t, if i % 2 == 0 { 0.2 } else { 0.26 }));
    }
    b.paint(Paint::B.gloss(0.35));
    for i in 0..3 {
        feather(&mut b, 0.42 + 0.56 * i as f32, 0.06, Vec3::new(0.54, 0.78, 0.36));
    }
    b.paint(Paint::A.gloss(0.25)).move_to(ARM * 0.5, 0.06, 0.0).block(Vec3::new(ARM + 0.4, 0.44, 0.5), 0.2, 2);
    b.done()
}

fn hand() -> MeshData {
    let mut b = Builder::new();
    b.paint(Paint::A.gloss(0.25));
    for i in 0..5 {
        let t = i as f32 / 4.0;
        feather(&mut b, 0.16 + 0.95 * t, 0.1 + 1.12 * t, Vec3::new(0.52, 1.85 + 0.25 * (t * PI).sin(), if i % 2 == 0 { 0.2 } else { 0.26 }));
    }
    b.paint(Paint::B.gloss(0.35));
    for i in 0..3 {
        let t = i as f32 / 2.0;
        feather(&mut b, 0.2 + 0.82 * t, 0.12 + 0.95 * t, Vec3::new(0.5, 0.86, 0.36));
    }
    b.paint(Paint::A.gloss(0.25)).move_to(0.55, 0.05, 0.0).block(Vec3::new(1.5, 0.4, 0.48), 0.2, 2);
    b.done()
}

impl Wings {
    pub fn new(meshes: &mut Meshes) -> Self {
        let mut add = |mut mesh: MeshData| {
            strip(&mut mesh);
            meshes.add(mesh)
        };
        Self { arm: add(arm()), hand: add(hand()), out: Spring::default(), clock: 0.0 }
    }

    pub fn fold(&mut self) {
        self.out = Spring::default();
    }

    pub fn step(&mut self, flying: bool, dt: f32) {
        if flying && self.out.value < 0.01 {
            self.clock = 0.0;
        }
        self.clock += dt;
        self.out.step(flying as u32 as f32, if flying { SPROUT } else { FOLD }, dt);
    }

    pub fn out(&self) -> bool {
        self.out.value > 0.02
    }

    // Down hard and up easy
    fn beat(&self, late: f32) -> f32 {
        let turn = self.clock * BEAT - late;
        wave(turn + 0.09 * wave(turn))
    }

    // Metres the beat lifts the body
    pub fn lift(&self) -> f32 {
        -BOB * self.beat(0.2) * self.out.value.clamp(0.0, 1.0)
    }

    pub fn draw(&self, parts: &Parts, queue: &mut Queue) {
        if !self.out() {
            return;
        }
        let out = self.out.value.max(0.0);
        let eager = 1.0 + EAGER * (-self.clock * 1.5).exp();
        let folded = FOLDED * (1.0 - out.min(1.0));
        let arm = LIFTED + SWING * eager * self.beat(0.0) + folded;
        let hand = WHIP * eager * self.beat(LATE) - folded;
        for side in [1.0, -1.0] {
            let hinge = Vec3::new(SHOULDER.x * side, SHOULDER.y, SHOULDER.z);
            let turn = Quat::from_rotation_x(PITCHED) * Quat::from_rotation_y(if side > 0.0 { arm } else { PI - arm }) * Quat::from_rotation_z(SWEPT);
            let shoulder = parts[0] * Affine3A::from_scale_rotation_translation(Vec3::splat(out * SIZE), turn, hinge);
            let wrist = shoulder * Affine3A::from_rotation_translation(Quat::from_rotation_y(hand * side), Vec3::X * ARM);
            queue.push(self.arm, shoulder, FEATHERS[0], FEATHERS[1]);
            queue.push(self.hand, wrist, FEATHERS[0], FEATHERS[1]);
        }
    }
}
