use super::audience::{Audience, WILDLY};
use super::models::{Fan, Pit};
use super::{Scene, Theme};
use crate::character::{Act, Job, Wardrobe};
use crate::core::{Rgb, Rng, Spring, Tune, color::WHITE, mix, ramp, wave};
use crate::course::hole::{Bump, DEPTH, NECK, reach};
use crate::course::{Course, Hole, Restaurant};
use crate::fx::Strike;
use crate::render::{MeshId, Queue, View};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::{PI, TAU};

// Metres from the middle of the mouth at which any of it is drawn, and at which what is far down is
const SEEN: f32 = 260.0;
const INSIDE: f32 = 45.0;
// The restaurant's front is this far behind the middle of the cave
const SHOP: f32 = 7.4;
// The badge over the burger place's sign
const BADGE: Vec3 = Vec3::new(0.0, 8.75, 0.35);
const NOD: f32 = 0.05;
// How a bumped thing shakes, and how far, radians
const WOBBLE: Tune = Tune::new(3.2, 0.12);
const SHAKEN: f32 = 0.22;
// People round the mouth: how many, metres out, and how much of the way round the riders come in over is left free
const PEOPLE: usize = 22;
const RING: f32 = 17.6;
const GATE: f32 = 0.95;
const STONES: usize = 26;
const GEMS: usize = 38;
const STRINGS: usize = 17;
// Metres from the middle of a crystal or a string of lights to most of its skin
const TRINKET: f32 = 1.0;
const GEM: [Rgb; 4] = [Rgb::hex(0x4fe3ff), Rgb::hex(0xff7ad0), Rgb::hex(0xb48cff), Rgb::hex(0x7dffb0)];
// Metres up at which the light starts to change on the way down, and at which it is the cave's own
const DUSK: f32 = 2.0;
const DARK: f32 = -14.0;

struct Piece {
    mesh: MeshId,
    at: Affine3A,
    a: Rgb,
    b: Rgb,
}

struct Bumped {
    mesh: MeshId,
    bump: Bump,
    shake: Spring,
}

// The rocky hole at the end of some levels, with a restaurant at the bottom
pub struct Pitfall {
    models: Pit,
    // Takes the hole's space to the world's
    at: Affine3A,
    dug: bool,
    top: Vec<Piece>,
    deep: Vec<Piece>,
    // Small things on the wall that the eye comes close to
    trinkets: Vec<Piece>,
    bumps: Vec<Bumped>,
    crowd: Audience,
    staff: Audience,
    clock: f32,
    badge: Option<Affine3A>,
}

fn round(turn: f32, far: f32, up: f32) -> Vec3 {
    Vec3::new(turn.sin() * far, up, turn.cos() * far)
}

fn sized(at: Vec3, turn: Quat, size: Vec3) -> Affine3A {
    Affine3A::from_scale_rotation_translation(size, turn, at)
}

impl Pitfall {
    pub fn new(models: Pit) -> Self {
        Self {
            models,
            at: Affine3A::IDENTITY,
            dug: false,
            top: Vec::new(),
            deep: Vec::new(),
            trinkets: Vec::new(),
            bumps: Vec::new(),
            crowd: Audience::default(),
            staff: Audience::default(),
            clock: 0.0,
            badge: None,
        }
    }

    pub fn build(&mut self, course: &Course, theme: &Theme, wardrobe: &Wardrobe) {
        self.top.clear();
        self.deep.clear();
        self.trinkets.clear();
        self.bumps.clear();
        self.crowd.gather(course.pool);
        self.dug = course.hole.is_some();
        self.badge = None;
        let Some(hole) = &course.hole else { return };
        self.at = Affine3A::from_rotation_translation(hole.turn, hole.mouth);
        self.staff.gather(hole.world(-Vec3::Y * DEPTH));
        let mut rng = Rng::new(course.level as u64 + 6100);
        for bump in &hole.bumps {
            self.bumps.push(Bumped { mesh: self.models.bumps[bump.kind as usize], bump: *bump, shake: Spring::default() });
        }
        self.dress(hole, theme, &mut rng);
        self.furnish(hole, course.level, wardrobe);
        for i in 0..PEOPLE {
            let turn = mix(GATE, TAU - GATE, (i as f32 + 0.5) / PEOPLE as f32);
            let at = round(turn, RING + 1.1 * (i % 2) as f32, 0.62 + 0.15 * ((i + 1) % 2) as f32);
            self.crowd.join(hole.world(at), hole.turn * Quat::from_rotation_y(turn + PI), course.level, wardrobe);
        }
    }

    fn put(&mut self, deep: bool, mesh: MeshId, at: Affine3A, a: Rgb, b: Rgb) {
        let piece = Piece { mesh, at: self.at * at, a, b };
        if deep { &mut self.deep } else { &mut self.top }.push(piece);
    }

    // The rock itself, with loose stones, crystals and strings of lights
    fn dress(&mut self, hole: &Hole, theme: &Theme, rng: &mut Rng) {
        let (rock, ground) = match theme.scene {
            Scene::NewYork => (0xd9b08c, 0xc9c4cc),
            Scene::Christmas => (0xb9a3c4, 0xffffff),
            Scene::Coney => (0xe3b277, 0xffe2a0),
            Scene::Broadway => (0xc98fb8, 0xb9a0dc),
            Scene::Park => (0xd3a070, 0x86c443),
        };
        let (rock, ground) = (Rgb::hex(rock), Rgb::hex(ground));
        let down = Affine3A::from_translation(-Vec3::Y * DEPTH);
        self.put(false, self.models.walls, Affine3A::IDENTITY, WHITE, WHITE);
        self.put(false, self.models.rim, Affine3A::IDENTITY, rock, ground);
        let (a, b) = match hole.restaurant {
            Restaurant::Wendys => (0xf7e6d0, 0xe2695a),
            Restaurant::TraderJoes => (0xf3dcb0, 0xd99a5c),
        };
        self.put(true, self.models.paving, down, Rgb::hex(a), Rgb::hex(b));
        for side in [-1.0, 1.0] {
            let turn = PI + side * 2.05;
            self.put(false, self.models.notice, sized(round(turn, 18.6, 0.4), Quat::from_rotation_y(0.0), Vec3::ONE), WHITE, WHITE);
        }

        for i in 0..STONES {
            let turn = (i as f32 + rng.unit()) / STONES as f32 * TAU;
            let size = rng.range(0.6, 1.5);
            let up = 1.3 - size * 0.25;
            let at = sized(round(turn, reach(turn, 0.0) + 1.0, up), Quat::from_rotation_y(turn), Vec3::new(size * 1.3, size, size));
            self.put(false, self.models.stone, at, rock.scale(rng.range(0.85, 1.05)), WHITE);
            // Round the foot of the cave, clear of the restaurant
            if (turn - PI).abs() > 0.95 {
                let at = sized(round(turn, 13.9, -DEPTH - 0.1), Quat::from_rotation_y(turn * 3.0), Vec3::new(size * 1.6, size * 1.3, size * 1.6));
                self.put(true, self.models.stone, at, Rgb::hex(0xd98a62).scale(rng.range(0.85, 1.05)), WHITE);
            }
        }
        for i in 0..GEMS {
            let depth = mix(9.0, NECK - 3.0, (i as f32 + rng.unit()) / GEMS as f32);
            let turn = i as f32 * 2.4 + rng.signed() * 0.4;
            let tilt = Quat::from_rotation_y(turn + PI) * Quat::from_rotation_x(1.0);
            let at = sized(round(turn, reach(turn, depth) + 0.1, -depth), tilt, Vec3::splat(rng.range(0.9, 1.7)));
            self.trinkets.push(Piece { mesh: self.models.crystals, at: self.at * at, a: GEM[i % GEM.len()], b: WHITE });
        }
        for (i, turn) in [1.9, 2.25, -1.95, -2.3, 0.9, -0.7].into_iter().enumerate() {
            let at = sized(round(turn, 12.4, -DEPTH), Quat::from_rotation_y(turn * 2.0), Vec3::splat(rng.range(1.5, 2.6)));
            self.put(true, self.models.crystals, at, GEM[i % GEM.len()], WHITE);
        }
        for i in 0..STRINGS {
            let depth = mix(16.0, NECK - 6.0, i as f32 / (STRINGS - 1) as f32);
            let turn = i as f32 * 1.9;
            let at = sized(round(turn, reach(turn, depth) - 0.55, -depth), Quat::from_rotation_y(turn + PI), Vec3::ONE);
            self.trinkets.push(Piece { mesh: self.models.lights, at: self.at * at, a: WHITE, b: WHITE });
        }
        for i in 0..7 {
            // None hang in front of the restaurant's sign
            let turn = PI + mix(0.9, TAU - 0.9, i as f32 / 6.0);
            let at = sized(round(turn, rng.range(7.2, 9.6), 10.6 - DEPTH), Quat::from_rotation_y(turn), Vec3::splat(rng.range(0.7, 1.2)));
            self.put(true, self.models.icicle, at, Rgb::hex(0xd1766a), WHITE);
        }
        for (x, y, z, yaw) in [(-7.2, 7.4, -4.0, 0.5), (7.2, 7.4, -4.0, -0.5), (-9.2, 6.6, 0.4, 1.1), (9.2, 6.6, 0.4, -1.1)] {
            let at = sized(Vec3::new(x, y - DEPTH, z), Quat::from_rotation_y(yaw), Vec3::splat(1.15));
            self.put(true, self.models.lights, at, WHITE, WHITE);
        }
    }

    fn furnish(&mut self, hole: &Hole, level: u32, wardrobe: &Wardrobe) {
        let front = Vec3::new(0.0, -DEPTH, -SHOP);
        let shop = self.models.shop(hole.restaurant);
        let (face, yard) = (shop.front, shop.yard);
        self.put(true, face, Affine3A::from_translation(front), WHITE, WHITE);
        self.put(true, yard, Affine3A::from_translation(front), WHITE, WHITE);
        let jobs: &[(Job, f32, f32, f32, f32)] = match hole.restaurant {
            Restaurant::Wendys => {
                self.badge = Some(self.at * Affine3A::from_translation(front + BADGE));
                &[(Job::Girl, 1.9, 0.0, 1.5, -0.2), (Job::Cook, -1.9, 0.0, 1.5, 0.25), (Job::Cook, -4.6, 0.0, 2.6, 0.5)]
            }
            Restaurant::TraderJoes => &[(Job::Crew, 1.8, 0.0, 1.9, -0.2), (Job::Mate, -1.6, 0.0, 1.9, 0.25), (Job::Crew, 5.4, 0.0, 2.7, -0.5)],
        };
        for (i, (job, x, y, z, yaw)) in jobs.iter().enumerate() {
            let at = hole.world(front + Vec3::new(*x, *y, *z));
            self.staff.invite(at, hole.turn * Quat::from_rotation_y(*yaw), wardrobe.uniform(*job, level + i as u32));
        }
    }

    // `strikes` is what riders bumped into since the last frame, and leaves empty
    pub fn step(&mut self, player: Vec3, strikes: &mut Vec<Strike>, dt: f32) {
        self.clock += dt;
        for s in strikes.drain(..) {
            if let Some(bump) = self.bumps.get_mut(s.bump) {
                bump.shake.kick(SHAKEN * (0.4 + 0.6 * s.strength), WOBBLE);
            }
        }
        if self.dug {
            self.bumps.iter_mut().for_each(|b| {
                b.shake.step(0.0, WOBBLE, dt);
            });
            self.crowd.step(player, WILDLY, dt);
            self.staff.step(player, [Act::Wave, Act::Cheer, Act::Wave], dt);
        }
    }

    pub fn draw(&self, view: &View, wardrobe: &Wardrobe, fan: &Fan, queue: &mut Queue) {
        let mouth = Vec3::from(self.at.translation);
        let near = view.eye.distance(mouth);
        if !self.dug || near > SEEN {
            return;
        }
        self.top.iter().for_each(|p| queue.push(p.mesh, p.at, p.a, p.b));
        // Nobody sees far down before they are over it
        if near < INSIDE || view.eye.y < mouth.y {
            for Bumped { mesh, bump, shake } in &self.bumps {
                let Some(shy) = view.shy(bump.pos, bump.skin(view.eye).0) else { continue };
                let shaken = bump.turn * Quat::from_rotation_x(shake.value) * Quat::from_rotation_z(shake.value * 0.6);
                queue.push(*mesh, shy * Affine3A::from_rotation_translation(shaken, bump.pos), WHITE, WHITE);
            }
            for p in &self.trinkets {
                let middle = Vec3::from(p.at.translation);
                let Some(shy) = view.shy(middle, middle.distance(view.eye) - TRINKET) else { continue };
                queue.push(p.mesh, shy * p.at, p.a, p.b);
            }
            self.deep.iter().for_each(|p| queue.push(p.mesh, p.at, p.a, p.b));
            if let Some(badge) = self.badge {
                let nod = Affine3A::from_rotation_z(NOD * wave(self.clock * 0.5));
                queue.push(self.models.girl, badge * nod, WHITE, WHITE);
            }
            self.staff.draw(view, wardrobe, fan, queue);
        }
        if view.eye.y > mouth.y - 6.0 {
            self.crowd.draw(view, wardrobe, fan, queue);
        }
    }
}

// The light of a level changes to the cave's own as the eye goes down the hole
pub fn light(theme: &Theme, hole: &Hole, eye: Vec3) -> Theme {
    let share = ramp(DUSK, DARK, eye.y - hole.mouth.y);
    let fade = |from: Rgb, to: u32| from.mix(Rgb::hex(to), share);
    let sun = hole.turn * Vec3::new(0.35, 0.8, 0.6);
    Theme {
        sun_direction: theme.sun_direction.lerp(sun.normalize(), share).normalize(),
        sun: fade(theme.sun, 0xffe2b8),
        sky: fade(theme.sky, 0xc9b4e8),
        horizon: fade(theme.horizon, 0xe9a27c),
        bounce: fade(theme.bounce, 0xf0a878),
        night: theme.night * (1.0 - share),
        snow: theme.snow * (1.0 - share),
        haze: mix(theme.haze, 0.004, share),
        ..*theme
    }
}

