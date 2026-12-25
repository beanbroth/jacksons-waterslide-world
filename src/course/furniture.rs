use super::models::{ARCH_HALF, DISC_HEIGHT, GATE_HALF, Models};
use super::pillars::Pillars;
use super::section::TRIM;
use super::{Course, Flavor, Frame, Lane};
use crate::core::color::{INK, STEEL, WHITE};
use crate::core::{Rgb, wave};
use crate::render::{MeshId, Meshes, Queue};
use glam::{Affine3A, Mat3, Quat, Vec3};
use std::f32::consts::PI;

const FAR: f32 = 260.0;
const SMALL_FAR: f32 = 150.0;
const PAD_CHEVRONS: usize = 3;
const PAD_BLUE: Rgb = Rgb::hex(0x0b2f8a);
const PAD_DIM: Rgb = Rgb::hex(0x1a7dff);
const PAD_BRIGHT: Rgb = Rgb::hex(0x7dfcff);
const GATE_BLUE: Rgb = Rgb::hex(0x1f7bff);
const MARKER_YELLOW: Rgb = Rgb::hex(0xffd22e);
const MARKERS: usize = 3;
const MARKERS_APART: f32 = 5.0;
const BOARDS_APART: f32 = 13.0;
const SHARP_BEND: f32 = 0.02;

#[derive(Clone, Copy)]
pub struct Part {
    pub mesh: MeshId,
    pub at: Affine3A,
    pub a: Rgb,
    pub b: Rgb,
    // Too small to see from further than this
    pub far: f32,
}

impl Part {
    pub fn draw(&self, eye: Vec3, queue: &mut Queue) {
        if Vec3::from(self.at.translation).distance_squared(eye) < self.far * self.far {
            queue.push(self.mesh, self.at, self.a, self.b);
        }
    }
}

struct Sign {
    at: Affine3A,
    symbol: MeshId,
    color: Rgb,
    disc: Rgb,
    ink: Rgb,
}

// What stands on and under the slide: pillars, arches, boosters and markers
pub struct Furniture {
    models: Models,
    pillars: Pillars,
    still: Vec<Part>,
    signs: Vec<Sign>,
    pads: Vec<Affine3A>,
    flags: Vec<(Affine3A, Rgb)>,
    clock: f32,
}

fn standing(f: &Frame) -> Mat3 {
    Mat3::from_cols(f.right, f.up, -f.tangent)
}

impl Furniture {
    pub fn new(meshes: &mut Meshes) -> Self {
        Self {
            models: Models::new(meshes),
            pillars: Pillars::default(),
            still: Vec::new(),
            signs: Vec::new(),
            pads: Vec::new(),
            flags: Vec::new(),
            clock: 0.0,
        }
    }

    pub fn reset(&mut self, course: &Course) {
        self.pillars.reset(course, &self.models);
        self.still.clear();
        self.signs.clear();
        self.flags.clear();
        self.pads.clear();
        self.pads.extend(course.boosts.iter().map(|spot| {
            let f = course.frame(*spot);
            let up = f.normal(spot.x);
            let turned = Mat3::from_cols(f.tangent.cross(up), up, -f.tangent);
            Affine3A::from_mat3_translation(turned, f.point(spot.x) + up * 0.03)
        }));

        let top = course.lanes[0].frames[0];
        self.still.push(Part { mesh: self.models.deck, at: Affine3A::from_mat3_translation(standing(&top), top.pos), a: GATE_BLUE, b: STEEL, far: FAR });
        self.gate(&course.lanes[0].frame(16.0));
        for lane in &course.lanes {
            for f in [lane.frames[0], lane.frames[lane.frames.len() - 1]].iter().filter(|f| f.ridge > 0.0) {
                self.noses(f);
            }
            if lane.exits.len() > 1 {
                for exit in &lane.exits {
                    let branch = &course.lanes[exit.lane];
                    self.arch(&branch.frame(2.0), branch.flavor);
                }
            }
            self.boards(lane);
            if lane.jump {
                self.markers(lane.len(), |s| lane.frame(s));
            }
            if lane.exits.is_empty() {
                self.gate(&lane.frame(lane.len() - 1.0));
            }
        }
    }

    fn gate(&mut self, f: &Frame) {
        let fit = Mat3::from_diagonal(Vec3::new((f.half_width() + 0.1) / GATE_HALF, 1.0, 1.0));
        self.still.push(Part { mesh: self.models.gate, at: Affine3A::from_mat3_translation(standing(f) * fit, f.pos), a: GATE_BLUE, b: WHITE, far: FAR });
    }

    fn arch(&mut self, f: &Frame, flavor: Flavor) {
        let m = &self.models;
        let (symbol, color, disc, ink) = match flavor {
            Flavor::Trunk | Flavor::Stars => (m.star, Rgb::hex(0xffc21a), Rgb::hex(0x5a2bd6), Rgb::hex(0xffd22e)),
            Flavor::Boosts => (m.chevron, Rgb::hex(0x12a8ff), Rgb::hex(0x0a3c9e), PAD_BRIGHT),
            Flavor::Jumps => (m.arrow, Rgb::hex(0x2fc957), Rgb::hex(0x0d7436), WHITE),
            Flavor::Smash => (m.crate_, Rgb::hex(0xff7d1f), Rgb::hex(0xfff1da), Rgb::hex(0xc9833f)),
        };
        let at = Affine3A::from_mat3_translation(standing(f), f.pos);
        let fit = Affine3A::from_scale(Vec3::new((f.half_width() - 0.3) / ARCH_HALF, 1.0, 1.0));
        self.still.push(Part { mesh: m.arch, at: at * fit, a: color, b: WHITE, far: FAR });
        self.signs.push(Sign { at, symbol, color, disc, ink });
    }

    // Arrows along the outside of the sharper bends
    fn boards(&mut self, lane: &Lane) {
        let mut s = BOARDS_APART;
        while s < lane.len() - BOARDS_APART {
            let f = lane.frame(s);
            let bend = f.tangent.cross(lane.frame(s + 4.0).tangent).dot(Vec3::NEG_Y) / 4.0;
            if bend.abs() > SHARP_BEND && f.lanes < 2 {
                let out = -bend.signum();
                let facing = Mat3::from_rotation_y(-out * 0.4 + if out > 0.0 { PI } else { 0.0 }) * 0.85;
                let foot = f.point(out * f.half_width()) + f.right * out * 0.3;
                self.still.push(Part { mesh: self.models.board, at: Affine3A::from_mat3_translation(standing(&f) * facing, foot), a: WHITE, b: GATE_BLUE, far: SMALL_FAR });
            }
            s += BOARDS_APART;
        }
    }

    // Covers the ends of the branches' rims where they meet on a divider
    fn noses(&mut self, f: &Frame) {
        for lane in 1..f.lanes as usize {
            let x = lane as f32 * f.lane_width() - f.half_width();
            let at = Affine3A::from_mat3_translation(standing(f), f.point(x));
            self.still.push(Part { mesh: self.models.nose, at, a: TRIM, b: TRIM, far: SMALL_FAR });
        }
    }

    // Striped poles with pennants up both sides of a ramp
    fn markers(&mut self, end: f32, frame: impl Fn(f32) -> Frame) {
        for i in 0..MARKERS {
            let f = frame(end - 0.6 - i as f32 * MARKERS_APART);
            for side in [-1.0, 1.0] {
                let foot = f.point(side * f.half_width()) + f.right * side * 0.12;
                let lean = Mat3::from_rotation_z(-side * 0.18);
                let at = Affine3A::from_mat3_translation(standing(&f) * lean, foot);
                self.still.push(Part { mesh: self.models.pole, at, a: MARKER_YELLOW, b: INK, far: SMALL_FAR });
                self.flags.push((at, if i % 2 == 0 { MARKER_YELLOW } else { GATE_BLUE }));
            }
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.clock += dt;
    }

    pub fn draw(&self, eye: Vec3, queue: &mut Queue) {
        self.pillars.draw(eye, queue);
        let near = |at: &Affine3A, far: f32| Vec3::from(at.translation).distance_squared(eye) < far * far;
        self.still.iter().for_each(|p| p.draw(eye, queue));
        for (i, (at, color)) in self.flags.iter().enumerate().filter(|(_, f)| near(&f.0, SMALL_FAR)) {
            let flap = PI * 0.5 + 0.35 * wave(self.clock * 1.7 + i as f32 * 0.23) + 0.12 * wave(self.clock * 4.1 + i as f32 * 0.4);
            queue.push(self.models.flag, *at * Affine3A::from_rotation_y(flap), *color, *color);
        }
        for (i, sign) in self.signs.iter().enumerate().filter(|(_, s)| near(&s.at, FAR)) {
            self.sign(sign, i as f32 * 0.37, queue);
        }
        for pad in self.pads.iter().filter(|p| near(p, SMALL_FAR)) {
            queue.push(self.models.plate, *pad, PAD_BLUE, WHITE);
            for i in 0..PAD_CHEVRONS {
                let beat = (wave(self.clock * 1.5 - i as f32 * 0.2) * 0.5 + 0.5).powi(2);
                let at = Vec3::new(0.0, 0.08, 1.1 - 1.15 * i as f32);
                let turn = Quat::from_rotation_x(-PI * 0.5);
                let color = PAD_DIM.mix(PAD_BRIGHT, beat);
                queue.push(self.models.chevron, *pad * Affine3A::from_rotation_translation(turn, at), color, color);
            }
        }
    }

    fn sign(&self, sign: &Sign, phase: f32, queue: &mut Queue) {
        let sway = Quat::from_rotation_y(0.22 * wave(self.clock * 0.35 + phase)) * Quat::from_rotation_z(0.06 * wave(self.clock * 0.5 + phase));
        let hub = sign.at * Affine3A::from_rotation_translation(sway, Vec3::Y * (DISC_HEIGHT + 0.12 * wave(self.clock * 0.6 + phase)));
        queue.push(self.models.disc, hub, sign.disc, sign.color);
        let beat = 1.0 + 0.07 * wave(self.clock * 1.4 + phase);
        let mut symbol = |x: f32, y: f32, z: f32, size: Vec3, turn: Quat| {
            let at = Affine3A::from_scale_rotation_translation(size * beat, turn, Vec3::new(x, y, z));
            queue.push(sign.symbol, hub * at, sign.ink, sign.ink.scale(0.6));
        };
        if sign.symbol == self.models.chevron {
            for y in [-0.65, 0.4] {
                symbol(0.0, y, 0.32, Vec3::new(1.45, 1.6, 1.8), Quat::IDENTITY);
            }
        } else if sign.symbol == self.models.crate_ {
            symbol(0.0, 0.0, 0.2, Vec3::splat(1.3), Quat::from_rotation_y(0.35));
        } else {
            symbol(0.0, 0.0, 0.3, Vec3::splat(1.3), Quat::IDENTITY);
        }
    }
}
