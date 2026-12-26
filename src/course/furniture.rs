use super::pillars::Pillars;
use super::stream::SURFACE;
use super::{Course, Flavor, Frame, Lane};
use crate::core::color::{INK, WHITE};
use crate::core::{Rgb, wave};
use crate::render::{Library, MeshId, Meshes, Queue};
use crate::world::{Scene, Theme, WORLDS};
use glam::{Affine3A, Mat3, Quat, Vec3};
use std::f32::consts::PI;

const FAR: f32 = 260.0;
const SMALL_FAR: f32 = 150.0;
const PAD_CHEVRONS: usize = 3;
const PAD_DIM: Rgb = Rgb::hex(0x1a7dff);
const PAD_BRIGHT: Rgb = Rgb::hex(0x7dfcff);
const SIGN_YELLOW: Rgb = Rgb::hex(0xffc81c);
// What the arch before a loop and its sign are painted
const LOOP_PAINTS: [Rgb; 2] = [Rgb::hex(0xff4f9e), Rgb::hex(0x5a2bd6)];
const PENNANT: Rgb = Rgb::hex(0x1f7bff);
const MARKERS: usize = 3;
const MARKERS_APART: f32 = 5.0;
const BOARDS_APART: f32 = 13.0;
const SHARP_BEND: f32 = 0.02;
// The height of a rim that gates and arches stand on
const RIM: f32 = 2.1;
// Half the width between an arch's legs as it is modelled
const ARCH_HALF: f32 = 3.8;
const SIGN_HEIGHT: f32 = 8.9;
const BANNER_HEIGHT: f32 = 7.7;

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
    mark: MeshId,
    disc: Rgb,
    // Turns in front of the mark
    shown: Option<MeshId>,
}

// From web/models/props.bin, all facing the riders: x to their right, y up, z back at them
struct Models {
    tower: MeshId,
    girder: MeshId,
    start: MeshId,
    finish: MeshId,
    arch: MeshId,
    sign: MeshId,
    star: MeshId,
    looped: MeshId,
    arrow: MeshId,
    chevrons: MeshId,
    burst: MeshId,
    // Points along x on both of its faces
    board: MeshId,
    boost: MeshId,
    boost_chevron: MeshId,
    marker: MeshId,
    flag: MeshId,
    deck: MeshId,
    // What the stacks of each world are made of
    stacked: [MeshId; WORLDS.len()],
}

// What a world paints its gates and rails, and the globes on top
fn paints(scene: Scene) -> [Rgb; 2] {
    match scene {
        Scene::NewYork => [Rgb::hex(0x14724a), Rgb::hex(0x2fd06c)],
        Scene::Christmas => [Rgb::hex(0xd8242f), Rgb::hex(0x2fd06c)],
        Scene::Coney => [Rgb::hex(0x1f7bff), Rgb::hex(0xffd22e)],
        Scene::Broadway => [Rgb::hex(0x6a35e0), Rgb::hex(0xffb52e)],
        Scene::Park => [Rgb::hex(0x2c7a3f), Rgb::hex(0xff9a2e)],
    }
}

pub struct Furniture {
    models: Models,
    pillars: Pillars,
    paints: [Rgb; 2],
    scene: Scene,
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
    pub fn new(meshes: &mut Meshes, library: &Library) -> Self {
        let get = |name: &str| library.get(name).mesh;
        Self {
            models: Models {
                tower: get("gate_tower"),
                girder: get("gate_girder"),
                start: get("gate_start"),
                finish: get("gate_finish"),
                arch: get("fork_arch"),
                sign: get("fork_sign"),
                star: get("mark_star"),
                looped: get("mark_loop"),
                arrow: get("mark_arrow"),
                chevrons: get("mark_chevron"),
                burst: get("mark_burst"),
                board: get("board"),
                boost: get("boost"),
                boost_chevron: get("boost_chevron"),
                marker: get("marker"),
                flag: get("pennant"),
                deck: get("deck"),
                stacked: WORLDS.map(|scene| {
                    get(match scene {
                        Scene::NewYork => "prop_taxi_barrel",
                        Scene::Christmas => "prop_present",
                        Scene::Coney => "prop_popcorn",
                        Scene::Broadway => "prop_drum",
                        Scene::Park => "prop_barrel",
                    })
                }),
            },
            pillars: Pillars::new(meshes, library),
            paints: paints(Scene::NewYork),
            scene: Scene::NewYork,
            still: Vec::new(),
            signs: Vec::new(),
            pads: Vec::new(),
            flags: Vec::new(),
            clock: 0.0,
        }
    }

    pub fn reset(&mut self, course: &Course) {
        self.pillars.reset(course);
        self.scene = Theme::of(course.level).scene;
        self.paints = paints(self.scene);
        self.still.clear();
        self.signs.clear();
        self.flags.clear();
        self.pads.clear();
        self.pads.extend(course.boosts.iter().map(|spot| {
            let f = course.frame(*spot);
            let up = f.normal(spot.x);
            let turned = Mat3::from_cols(f.tangent.cross(up), up, -f.tangent);
            Affine3A::from_mat3_translation(turned, f.point(spot.x) + up * SURFACE)
        }));

        let top = course.lanes[0].frames[0];
        let at = Affine3A::from_mat3_translation(standing(&top), top.pos);
        self.still.push(Part { mesh: self.models.deck, at, a: self.paints[1], b: self.paints[0], far: FAR });
        self.gate(&course.lanes[0].frame(16.0), self.models.start);
        if let Some(spot) = course.loop_arch() {
            self.arch(&course.frame(spot), self.models.looped, LOOP_PAINTS, None);
        }
        for (n, lane) in course.lanes.iter().enumerate() {
            if lane.exits.len() > 1 {
                for exit in &lane.exits {
                    let branch = &course.lanes[exit.lane];
                    self.fork_arch(&branch.frame(2.0), branch.flavor);
                }
            }
            self.boards(lane, |s| course.leaps.iter().any(|l| l.spot.lane == n && l.over(s)));
            if lane.jump {
                self.markers(lane.len(), |s| lane.frame(s));
            }
            if lane.exits.is_empty() {
                self.gate(&lane.frame(lane.len() - 1.0), self.models.finish);
            }
        }
    }

    fn gate(&mut self, f: &Frame, banner: MeshId) {
        let [a, b] = self.paints;
        let at = Affine3A::from_mat3_translation(standing(f), f.pos);
        let half = f.half_width() + 0.1;
        let mut add = |mesh, on: Affine3A| self.still.push(Part { mesh, at: at * on, a, b, far: FAR });
        for x in [-half, half] {
            add(self.models.tower, Affine3A::from_translation(Vec3::new(x, RIM, 0.0)));
        }
        let up = Vec3::Y * BANNER_HEIGHT;
        add(self.models.girder, Affine3A::from_scale_rotation_translation(Vec3::new(half, 1.0, 1.0), Quat::IDENTITY, up));
        add(banner, Affine3A::from_translation(up + Vec3::Z * 0.5));
    }

    fn fork_arch(&mut self, f: &Frame, flavor: Flavor) {
        let m = &self.models;
        let (mark, paints) = match flavor {
            Flavor::Trunk | Flavor::Stars => (m.star, [Rgb::hex(0xffb81a), Rgb::hex(0x5a2bd6)]),
            Flavor::Boosts => (m.chevrons, [Rgb::hex(0x12a8ff), Rgb::hex(0x0f55e0)]),
            Flavor::Jumps => (m.arrow, [Rgb::hex(0x2fc957), Rgb::hex(0x0f9142)]),
            Flavor::Smash => (m.burst, [Rgb::hex(0xff7d1f), Rgb::hex(0xe8361c)]),
        };
        let shown = (flavor == Flavor::Smash).then(|| m.stacked[self.scene as usize]);
        self.arch(f, mark, paints, shown);
    }

    fn arch(&mut self, f: &Frame, mark: MeshId, [color, disc]: [Rgb; 2], shown: Option<MeshId>) {
        let at = Affine3A::from_mat3_translation(standing(f), f.pos);
        let fit = Affine3A::from_scale(Vec3::new((f.half_width() - 0.3) / ARCH_HALF, 1.0, 1.0));
        self.still.push(Part { mesh: self.models.arch, at: at * fit, a: color, b: WHITE, far: FAR });
        self.signs.push(Sign { at, mark, disc, shown });
    }

    fn boards(&mut self, lane: &Lane, leapt: impl Fn(f32) -> bool) {
        let mut s = BOARDS_APART;
        while s < lane.len() - BOARDS_APART {
            let f = lane.frame(s);
            let bend = f.tangent.cross(lane.frame(s + 4.0).tangent).dot(Vec3::NEG_Y) / 4.0;
            if bend.abs() > SHARP_BEND && f.lanes < 2 && !leapt(s) {
                let out = -bend.signum();
                let facing = Mat3::from_rotation_y(-out * 0.4 + if out > 0.0 { PI } else { 0.0 }) * 0.85;
                let foot = f.point(out * f.half_width()) + f.right * out * 0.3;
                let at = Affine3A::from_mat3_translation(standing(&f) * facing, foot);
                self.still.push(Part { mesh: self.models.board, at, a: SIGN_YELLOW, b: WHITE, far: SMALL_FAR });
            }
            s += BOARDS_APART;
        }
    }

    fn markers(&mut self, end: f32, frame: impl Fn(f32) -> Frame) {
        for i in 0..MARKERS {
            let f = frame(end - 0.6 - i as f32 * MARKERS_APART);
            for side in [-1.0, 1.0] {
                let foot = f.point(side * f.half_width()) + f.right * side * 0.12;
                let lean = Mat3::from_rotation_z(-side * 0.18);
                let at = Affine3A::from_mat3_translation(standing(&f) * lean, foot);
                self.still.push(Part { mesh: self.models.marker, at, a: SIGN_YELLOW, b: INK, far: SMALL_FAR });
                self.flags.push((at, if i % 2 == 0 { SIGN_YELLOW } else { PENNANT }));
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
            let beat = |i: usize| (wave(self.clock * 1.5 - i as f32 * 0.2) * 0.5 + 0.5).powi(2);
            queue.push(self.models.boost, *pad, WHITE, PAD_DIM.mix(PAD_BRIGHT, beat(0)));
            for i in 0..PAD_CHEVRONS {
                let color = PAD_DIM.mix(PAD_BRIGHT, beat(i));
                let at = Affine3A::from_translation(Vec3::new(0.0, 0.1, 1.3 - 1.25 * i as f32));
                queue.push(self.models.boost_chevron, *pad * at, color, color);
            }
        }
    }

    // On its neck above the arch, turning a little from side to side as if on a spring
    fn sign(&self, sign: &Sign, phase: f32, queue: &mut Queue) {
        let beat = |speed: f32| wave(self.clock * speed + phase);
        let sway = Quat::from_rotation_y(0.2 * beat(0.35));
        let hub = sign.at * Affine3A::from_rotation_translation(sway, Vec3::Y * SIGN_HEIGHT);
        queue.push(self.models.sign, hub, sign.disc, WHITE);
        let swell = Vec3::splat(1.0 + 0.06 * beat(1.4));
        let mark = Affine3A::from_scale_rotation_translation(swell, Quat::IDENTITY, Vec3::Z * 0.36);
        queue.push(sign.mark, hub * mark, WHITE, WHITE);
        if let Some(mesh) = sign.shown {
            let turn = Quat::from_rotation_x(0.2) * Quat::from_rotation_y(self.clock * 0.9);
            let at = Affine3A::from_scale_rotation_translation(swell * 1.45, turn, Vec3::Z * 1.0);
            queue.push(mesh, hub * at, PENNANT, SIGN_YELLOW);
        }
    }
}
