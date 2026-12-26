use super::Smash;
use super::bodies::{Bodies, Body, GRAVITY, fall};
use super::toys::{TOYS, tints};
use crate::core::color::{SLIDE_RED, STAR_GOLD, STEEL, WHITE};
use crate::core::{Rgb, Rng, Spring, Tune, mix, ramp};
use crate::course::bounce::{Bounce, MAT, RIM};
use crate::course::{Course, PropKind, bouncers};
use crate::fx::Fx;
use crate::render::{Builder, DENTS, Library, Mat, MeshId, Meshes, Model, Paint, Queue, RINGS};
use crate::sim::{BALL, Mode, Rider};
use crate::world::{Scene, Theme};
use glam::{Affine3A, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

// Seen and kept bouncing from no further than this
const FAR: f32 = 230.0;
const PADS: usize = 16;
const PAD_HIGH: f32 = 0.55;
// How the cloth swings once whoever stretched it has gone
const WOBBLE: Tune = Tune::new(2.1, 0.13);
// Metres it is stretched either side of a rider and of a toy, before the rim holds it
const WIDE: f32 = 3.4;
const SMALL: f32 = 1.7;
// How fast a toy pushes it down, how much the cloth may swing already for that to show, and the rest a toy has after it
const TAP: f32 = 7.0;
const CALM: f32 = 0.35;
const TAPPED: f32 = 0.2;
// A ripple's metres a second, seconds, and metres high for the hardest landing
const RUNS: f32 = 15.0;
const LASTS: f32 = 1.4;
const HIGH: f32 = 0.75;
// Speed that the hardest landing comes down at
const HARD: f32 = 30.0;
const TOYS_ON_IT: usize = 14;
const MOST_TOYS: usize = 40;
const TOY_SIZE: (f32, f32) = (1.3, 2.1);
// Speed the cloth gives a toy at least, more the more it bounces, and the most
const HOP: (f32, f32) = (7.0, 14.0);
const FLUNG: f32 = 19.0;
// Metres from the middle where toys turn back to leave the player in view, and how fast
const CORRAL: (f32, f32) = (7.0, 12.0);
const BACK: f32 = 6.0;
// How hard a slope of the cloth sends them downhill
const DOWNHILL: f32 = 3.0;
// How many go up to the next lane with the player, from how far round, and where they come down on it
const TOSSED: usize = 7;
const ROUND: f32 = 11.0;
const LANDS: (f32, f32) = (6.0, 26.0);
const TOSS_SECONDS: (f32, f32) = (1.9, 2.5);
// Metres round a rider's middle that push toys away, and how fast
const RIDER: f32 = 0.7;
const SHOVE: f32 = 6.0;
// The arrow over the player: metres up, and metres from the middle where it is full size and gone
const ARROW: f32 = 2.1;
const ARROW_SHOWS: (f32, f32) = (22.0, 30.0);

#[derive(Clone, Copy)]
struct Dent {
    at: Vec2,
    wide: f32,
    sag: Spring,
    // The rider in it
    by: Option<usize>,
}

#[derive(Clone, Copy)]
struct Ripple {
    at: Vec2,
    age: f32,
    high: f32,
}

const FLAT: Dent = Dent { at: Vec2::ZERO, wide: WIDE, sag: Spring::at(0.0), by: None };
const STILL: Ripple = Ripple { at: Vec2::ZERO, age: LASTS, high: 0.0 };

// The giant trampoline between two lanes: its cloth gives under whoever lands on it, and toys bounce on it for ever
pub struct Trampoline {
    pad: MeshId,
    hoop: MeshId,
    arrow: MeshId,
    // By PropKind
    toys: Vec<Model>,
    bounce: Option<Bounce>,
    level: u32,
    dents: [Dent; DENTS],
    ripples: [Ripple; RINGS],
    bodies: Bodies,
    mat: Mat,
    near: bool,
    // Where the player is over it
    player: Option<Vec3>,
}

// The cloth, its rings, and the two colours of the pads round it
fn paints(scene: Scene) -> [Rgb; 4] {
    match scene {
        Scene::NewYork => [0x1f63e8, 0x12b5e8, 0xffc20e, 0x25222e],
        Scene::Christmas => [0x1f9e4d, 0xffffff, 0xe8262b, 0xffffff],
        Scene::Coney => [0x1f8fff, 0x2fe0d0, 0xff5fa8, 0xffd22e],
        Scene::Broadway => [0x5a2bd6, 0xb43cff, 0xffb52e, 0xe0246a],
        Scene::Park => [0x2a8f45, 0x8fdc3c, 0xff9a2e, 0xfff2dc],
    }
    .map(Rgb::hex)
}

// One cushion of the rim, from the middle of the trampoline
fn pad(b: &mut Builder) {
    let (middle, half) = ((MAT + RIM) * 0.5 + 0.1, (RIM - MAT) * 0.5 + 0.1);
    let round = TAU / PADS as f32;
    let outline = |v: f32| {
        let (sin, cos) = (v * TAU).sin_cos();
        let puff = |c: f32| c.signum() * c.abs().powf(0.55);
        (Vec2::new(-half * puff(cos), -PAD_HIGH * puff(sin)), Vec2::new(-cos, -sin * 2.0).normalize())
    };
    b.paint(Paint::A.gloss(0.5)).surface(6, 12, |u, v| {
        let (at, n) = outline(v);
        // Pinched in at both ends, where it meets the next
        let ends = 1.0 - (2.0 * u - 1.0).powi(8) * 0.35;
        let (sin, cos) = ((u - 0.5) * (round - 0.012)).sin_cos();
        let out = Vec3::new(sin, 0.0, cos);
        (out * (middle + at.x * ends) + Vec3::Y * at.y * ends, out * n.x + Vec3::Y * n.y)
    });
}

impl Trampoline {
    pub fn new(meshes: &mut Meshes, library: &Library) -> Self {
        let (mut cushion, mut hoop, mut arrow) = (Builder::new(), Builder::new(), Builder::new());
        pad(&mut cushion);
        hoop.move_to(0.0, -PAD_HIGH, 0.0).paint(Paint::A.gloss(0.7)).torus(RIM - 1.0, 0.38, 48, 6);
        arrow.paint(Paint::A.glow(0.7)).lathe(&[(0.0, 0.0), (0.95, 1.4), (0.8, 1.6), (0.0, 1.6)], 12);
        Self {
            pad: meshes.add(cushion.done()),
            hoop: meshes.add(hoop.done()),
            arrow: meshes.add(arrow.done()),
            toys: TOYS.iter().filter_map(|t| t.models.first()).map(|m| library.get(m)).collect(),
            bounce: None,
            level: 1,
            dents: [FLAT; DENTS],
            ripples: [STILL; RINGS],
            bodies: Bodies::new(),
            mat: Mat {
                middle: Vec3::ZERO,
                radius: MAT,
                ahead: Vec3::NEG_Z,
                dents: [[0.0, 0.0, 0.0, 1.0]; DENTS],
                rings: [[0.0; 4]; RINGS],
                paints: [WHITE; 3],
            },
            near: false,
            player: None,
        }
    }

    pub fn reset(&mut self, course: &Course) {
        (self.bounce, self.level, self.near, self.player) = (course.bounce, course.level, false, None);
        (self.dents, self.ripples) = ([FLAT; DENTS], [STILL; RINGS]);
        self.bodies.live.clear();
        let Some(b) = &self.bounce else { return };
        let [cloth, rings, ..] = paints(Theme::of(course.level).scene);
        (self.mat.middle, self.mat.ahead, self.mat.paints) = (b.middle, b.ahead, [cloth, rings, STAR_GOLD]);
        let mut rng = Rng::new(course.level as u64 + 9000);
        for i in 0..TOYS_ON_IT {
            let kind = bouncers(course.level)[i % 3];
            let at = Vec2::from_angle(i as f32 * 2.4) * mix(CORRAL.0, CORRAL.1, (i as f32 + 0.5) / TOYS_ON_IT as f32);
            let body = self.toy(kind, i, b.middle + Vec3::new(at.x, rng.range(1.0, 5.0), at.y), rng.ball(), &mut rng);
            self.bodies.add(body);
        }
    }

    fn toy(&self, kind: PropKind, look: usize, pos: Vec3, vel: Vec3, rng: &mut Rng) -> Body {
        Body {
            pos,
            vel,
            turn: Quat::from_rotation_y(rng.range(0.0, TAU)),
            spin: rng.ball() * 5.0,
            feel: TOYS[kind as usize].feel,
            scale: rng.range(TOY_SIZE.0, TOY_SIZE.1),
            lane: 0,
            s: 0.0,
            left: f32::MAX,
            rest: 0.0,
            mesh: self.toys[kind as usize].mesh,
            tints: tints(kind, look),
            whole: Some(kind),
        }
    }

    // `riders` have the player first. What the player knocks off the ramp comes over from `smash`, and some of what is thrown
    // up with the player goes back there
    pub fn step<'a>(&mut self, course: &Course, riders: impl Iterator<Item = &'a Rider> + Clone, smash: &mut Smash, dt: f32, fx: &mut Fx) {
        let (Some(bounce), Some(player)) = (self.bounce, riders.clone().next()) else { return };
        self.near = player.pos.distance_squared(bounce.middle) < FAR * FAR;
        if !self.near || dt <= 0.0 {
            return;
        }
        self.player = matches!(player.mode, Mode::Fly | Mode::Mat).then_some(player.pos);
        let gone = self.dents.iter().any(|d| d.by == Some(0)) && player.mode != Mode::Mat;
        for dent in &mut self.dents {
            dent.by = dent.by.filter(|i| riders.clone().nth(*i).is_some_and(|r| r.mode == Mode::Mat));
        }
        for (i, rider) in riders.clone().enumerate().filter(|(_, r)| r.mode == Mode::Mat) {
            self.press(&bounce, i, rider, dt, fx);
        }
        let before = self.mat;
        self.swing(dt);

        for body in smash.taken(|b| b.pos.y < bounce.next().y + 6.0 && bounce.off(b.pos).length() < RIM) {
            if self.bodies.live.len() < MOST_TOYS {
                self.bodies.add(Body { left: if body.whole.is_some() { f32::MAX } else { body.left + 1.5 }, ..body });
            }
        }
        let after = self.mat;
        self.bodies.step(dt, |body, slice| hop(body, &after, &before, dt, slice));
        for i in 0..self.bodies.live.len() {
            let body = self.bodies.live[i];
            if body.rest + dt > TAPPED - 1e-3
                && let Some(dent) = self.calmest().filter(|d| swing(d) < CALM)
            {
                *dent = Dent { at: bounce.off(body.pos), wide: SMALL, sag: Spring { value: 0.0, speed: TAP * body.scale * 0.5 }, by: None };
            }
        }
        for rider in riders.clone().filter(|r| matches!(r.mode, Mode::Fly | Mode::Mat)) {
            for body in &mut self.bodies.live {
                let (off, reach) = (body.pos - rider.pos, body.radius() + RIDER);
                if off.length_squared() < reach * reach {
                    let away = off.normalize_or(Vec3::Y);
                    body.pos = rider.pos + away * reach;
                    body.vel += away * (SHOVE - (body.vel - rider.vel).dot(away)).max(0.0);
                }
            }
        }
        if gone && player.press.landings > 1 {
            self.toss(course, &bounce, player, smash, fx);
        }
    }

    // A rider pushes the cloth down as far as it has come
    fn press(&mut self, bounce: &Bounce, i: usize, rider: &Rider, dt: f32, fx: &mut Fx) {
        let at = bounce.off(rider.pos);
        let deep = (bounce.middle.y + BALL - rider.pos.y) / self.mat.hold(at).max(0.2);
        if let Some(dent) = self.dents.iter_mut().find(|d| d.by == Some(i)) {
            dent.sag.speed = (deep - dent.sag.value) / dt;
            (dent.at, dent.sag.value) = (at, deep);
            return;
        }
        if let Some(dent) = self.calmest() {
            *dent = Dent { at, wide: WIDE, sag: Spring::at(deep), by: Some(i) };
        }
        let hard = (-rider.vel.y / HARD).clamp(0.2, 1.0);
        if let Some(oldest) = self.ripples.iter_mut().max_by(|a, b| a.age.total_cmp(&b.age)) {
            *oldest = Ripple { at, age: 0.0, high: HIGH * hard };
        }
        fx.poof(rider.pos - Vec3::Y * BALL, Vec3::Y * 3.0, WHITE, 0.35 * hard);
        if rider.player {
            fx.shake.add(0.2 + 0.25 * hard);
        }
    }

    // The dent that nobody is in and that would be missed the least
    fn calmest(&mut self) -> Option<&mut Dent> {
        self.dents.iter_mut().filter(|d| d.by.is_none()).min_by(|a, b| swing(a).total_cmp(&swing(b)))
    }

    fn swing(&mut self, dt: f32) {
        for (dent, out) in self.dents.iter_mut().zip(&mut self.mat.dents) {
            if dent.by.is_none() {
                dent.sag.step(0.0, WOBBLE, dt);
            }
            *out = [dent.at.x, dent.at.y, dent.sag.value, dent.wide * dent.wide];
        }
        for (ripple, out) in self.ripples.iter_mut().zip(&mut self.mat.rings) {
            ripple.age = (ripple.age + dt).min(LASTS);
            let fading = 1.0 - ripple.age / LASTS;
            *out = [ripple.at.x, ripple.at.y, ripple.age * RUNS, ripple.high * fading * fading];
        }
    }

    // The toys round the player fly up to the next lane too
    fn toss(&mut self, course: &Course, bounce: &Bounce, player: &Rider, smash: &mut Smash, fx: &mut Fx) {
        let lane = bounce.lane + 1;
        for _ in 0..TOSSED {
            let far = |b: &Body| b.pos.distance_squared(player.pos);
            let whole = self.bodies.live.iter().enumerate().filter(|(_, b)| b.whole.is_some() && far(b) < ROUND * ROUND);
            let Some((i, _)) = whole.min_by(|a, b| far(a.1).total_cmp(&far(b.1))) else { return };
            let body = self.bodies.live.swap_remove(i);
            let s = fx.rng.range(LANDS.0, LANDS.1);
            let f = course.lanes[lane].frame(s);
            let to = f.point(fx.rng.signed() * f.half_width() * 0.6) + f.up * body.radius();
            let seconds = fx.rng.range(TOSS_SECONDS.0, TOSS_SECONDS.1);
            let vel = (to - body.pos) / seconds + Vec3::Y * GRAVITY * seconds * 0.5;
            smash.toss(Body {
                vel: vel * (1.0 + body.feel.drag * seconds * 0.5),
                spin: fx.rng.ball() * 9.0,
                lane,
                s: 0.0,
                left: seconds + fx.rng.range(1.5, 3.0),
                rest: seconds * 0.5,
                ..body
            });
        }
    }

    pub fn draw(&self, eye: Vec3, queue: &mut Queue) {
        let Some(bounce) = self.bounce.filter(|b| b.middle.distance_squared(eye) < FAR * FAR) else { return };
        let [.., one, two] = paints(Theme::of(self.level).scene);
        for i in 0..PADS {
            let turn = Affine3A::from_rotation_translation(Quat::from_rotation_y((i as f32 + 0.5) / PADS as f32 * TAU), bounce.middle);
            let color = if i % 2 == 0 { one } else { two };
            queue.push(self.pad, turn, color, color);
        }
        queue.push(self.hoop, Affine3A::from_translation(bounce.middle), STEEL, STEEL);
        let size = self.player.map_or(0.0, |pos| ramp(ARROW_SHOWS.1, ARROW_SHOWS.0, bounce.off(pos).length()));
        if let Some(pos) = self.player.filter(|_| size > 0.0) {
            queue.push(self.arrow, Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::IDENTITY, pos + Vec3::Y * ARROW), SLIDE_RED, SLIDE_RED);
        }
        for body in &self.bodies.live {
            queue.push(body.mesh, Affine3A::from_scale_rotation_translation(Vec3::splat(body.size()), body.turn, body.pos), body.tints[0], body.tints[1]);
        }
        queue.mat = Some(self.mat);
    }
}

fn swing(dent: &Dent) -> f32 {
    dent.sag.value.abs() + dent.sag.speed.abs() * 0.08
}

// A toy over the cloth, which is `mat` now and was `before` a `frame` ago
fn hop(body: &mut Body, mat: &Mat, before: &Mat, frame: f32, dt: f32) {
    fall(body, dt);
    let at = Vec2::new(body.pos.x - mat.middle.x, body.pos.z - mat.middle.z);
    let out = at.length();
    if !(CORRAL.0..CORRAL.1).contains(&out) {
        let way = at / out.max(0.1) * if out < CORRAL.0 { 1.0 } else { -1.0 };
        let slow = (BACK - Vec2::new(body.vel.x, body.vel.z).dot(way)).max(0.0);
        body.vel += Vec3::new(way.x, 0.0, way.y) * slow * (dt * 8.0).min(1.0);
    }
    let high = mat.high(at);
    let floor = mat.middle.y + high + body.radius();
    if body.pos.y > floor || out > mat.radius {
        return;
    }
    let slope = Vec2::new(mat.high(at + Vec2::X * 0.5), mat.high(at + Vec2::Y * 0.5)) - high;
    let lift = (high - before.high(at)) / frame;
    let hop = HOP.0 + (HOP.1 - HOP.0) * body.feel.bounce * (0.5 + 0.5 * (body.turn.x * PI).sin().abs());
    (body.pos.y, body.rest) = (floor, TAPPED);
    body.vel.y = if body.vel.y < -2.0 { hop.max(-body.vel.y * body.feel.bounce) } else { 0.0 }.max(lift).min(FLUNG);
    body.vel -= Vec3::new(slope.x, 0.0, slope.y) * DOWNHILL;
    body.spin += Vec3::new(body.vel.z, 0.0, -body.vel.x) * 0.4;
}
