use super::models::{Kind, Models};
use super::piece::{Motion, Piece};
use super::{Ground, Scene, Theme};
use crate::core::{Rgb, color::WHITE, mix, ramp, wave};
use crate::render::{Library, Meshes, Queue, Slot, Sprite, SpriteShape, View};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::FRAC_PI_2;

// Where the character stands on the title and wardrobe screens, facing +z, out of sight of any slide
pub const STAGE: Vec3 = Vec3::new(0.0, 48.0, 4000.0);

// Where the camera stands and what it looks at, from the stage, and where the tree goes and how big it is. The menu's column takes the left
// of a wide screen and the bottom of a tall one
struct Shot {
    eye: Vec3,
    target: Vec3,
    tree: Vec3,
    grown: f32,
}
const WIDE: Shot = Shot { eye: Vec3::new(-1.1, 1.25, 4.9), target: Vec3::new(-1.1, 1.2, 0.0), tree: Vec3::new(2.55, -0.17, -2.75), grown: 0.7 };
const TALL: Shot = Shot { eye: Vec3::new(0.12, 0.95, 7.2), target: Vec3::new(0.12, 0.04, 0.0), tree: Vec3::new(1.0, -0.17, -2.7), grown: 0.63 };
// Closer, with room over the head for what Dash says
const WIDE_HELLO: Shot = Shot { eye: Vec3::new(-0.8, 1.3, 4.5), target: Vec3::new(-0.8, 1.2, 0.0), ..WIDE };
const TALL_HELLO: Shot = Shot { eye: Vec3::new(0.15, 1.2, 6.4), target: Vec3::new(0.15, 1.45, 0.0), ..TALL };
const FOV: f32 = 0.75;

const STAR: Vec3 = Vec3::new(0.0, 4.54, 0.0);
// Turns a second the lights take to go from one half to the other, and the least they glow
const TWINKLE: f32 = 0.45;
const DIM: f32 = 0.66;
// Vertices of one bulb are never further apart than this
const BULB: f32 = 0.16;
const HALO: f32 = 0.34;
const POOL: f32 = 0.45;
// How far the snow is under the character's feet
const SNOW: f32 = 0.12;
const MOON: Vec3 = Vec3::new(17.3, 42.2, -143.0);

// A toy train goes round the tree. Model, colours, size, and metres behind the engine and up from the rails, before the
// tree's own size. RAILS is mirrored in art/models/stage/stage.py
struct Car {
    name: &'static str,
    colors: (u32, u32),
    size: f32,
    back: f32,
    up: f32,
}
const TRAIN: [Car; 4] = [
    Car { name: "train", colors: (0xffffff, 0xffffff), size: 0.13, back: 0.0, up: 0.05 },
    Car { name: "gift", colors: (0xe3202c, 0xffc233), size: 0.34, back: 1.0, up: 0.13 },
    Car { name: "gift", colors: (0x2c6bd8, 0xffffff), size: 0.34, back: 1.5, up: 0.13 },
    Car { name: "gift", colors: (0x8a5cf0, 0xffd23f), size: 0.34, back: 2.0, up: 0.13 },
];
const RAILS: f32 = 2.0;
const LAP_SECONDS: f32 = 11.0;
// Near enough to never be left out for being small
const TOY_SIGHT: f32 = 60.0;

// Santa flies past from left to right: metres from the stage at the start and the end, and seconds for that and the rest
const PASS: [Vec3; 2] = [Vec3::new(-95.0, 22.0, -118.0), Vec3::new(105.0, 46.0, -132.0)];
const PASS_SECONDS: f32 = 15.0;
const REST_SECONDS: f32 = 9.0;

pub fn theme() -> Theme {
    Theme {
        name: "HOME",
        scene: Scene::Christmas,
        sun_direction: Vec3::new(-0.5, 0.55, 0.62).normalize(),
        sun: Rgb::hex(0xffecd8),
        sky: Rgb::hex(0x3658c8),
        horizon: Rgb::hex(0xffbfa0),
        bounce: Rgb::hex(0xa9b0f0),
        sea: Rgb::hex(0x55a2ec),
        shallows: Rgb::hex(0xa4e6f8),
        cloud: Rgb::hex(0xfff2fa),
        night: 0.35,
        snow: 0.5,
        haze: 0.006,
        ground: Ground::Sea,
    }
}

// A snowy rooftop in New York at Christmas
pub struct Stage {
    deck: Piece,
    tree: Piece,
    skyline: Piece,
    train: [Piece; TRAIN.len()],
    // By piece, the deck's and the tree's: place, colour and which half it twinkles with
    bulbs: [Vec<(Vec3, Rgb, bool)>; 2],
}

// Finds the bulbs in a model by the tint slots only they use
fn bulbs(piece: &Piece, meshes: &Meshes) -> Vec<(Vec3, Rgb, bool)> {
    let mut found: Vec<(Vec3, Rgb, bool)> = Vec::new();
    for v in &meshes.0[piece.model.mesh.0 as usize].verts {
        let [r, g, b, slot] = v.color;
        let at = Vec3::from(v.pos);
        if slot != 0 && !found.iter().any(|f| f.0.distance(at) < BULB) {
            found.push((at, Rgb([r, g, b, 255]), slot == Slot::A as u8));
        }
    }
    found
}

impl Stage {
    pub fn new(library: &Library, meshes: &Meshes) -> Self {
        let piece = |name| Piece::new(library, name, STAGE, 0.0);
        let (deck, tree) = (piece("stage_deck"), piece("stage_tree"));
        let train = TRAIN.map(|car| {
            let yaw = -car.back / RAILS;
            Piece { sight: TOY_SIGHT, ..Piece::new(library, car.name, STAGE, yaw).tint(Rgb::hex(car.colors.0), Rgb::hex(car.colors.1)) }
        });
        Self { deck, tree, skyline: piece("stage_skyline"), train, bulbs: [bulbs(&deck, meshes), bulbs(&tree, meshes)] }
    }

    // Sets the scene for a screen `aspect` times as wide as high. Returns the eye, what it looks at and how much it sees
    pub fn frame(&mut self, aspect: f32, hello: bool, clock: f32) -> (Vec3, Vec3, f32) {
        let shot = match (aspect > 1.0, hello) {
            (true, false) => WIDE,
            (true, true) => WIDE_HELLO,
            (false, false) => TALL,
            (false, true) => TALL_HELLO,
        };
        self.tree = Piece { pos: STAGE + shot.tree, scale: Vec3::splat(shot.grown), ..self.tree };
        for (piece, car) in self.train.iter_mut().zip(&TRAIN) {
            piece.pos = self.tree.pos + Vec3::Y * car.up * shot.grown;
            piece.scale = Vec3::splat(car.size * shot.grown);
            piece.motion = Motion::Circle(RAILS * shot.grown, LAP_SECONDS);
        }
        let drift = Vec3::new(0.12 * wave(clock * 0.05), 0.05 * wave(clock * 0.08), 0.0);
        (STAGE + shot.eye + drift, STAGE + shot.target, FOV)
    }

    pub fn draw(&self, models: &Models, clock: f32, view: &View, queue: &mut Queue) {
        let beat = wave(clock * TWINKLE);
        let lamp = |on: f32| WHITE.scale(mix(DIM, 1.0, ramp(-0.5, 0.5, on)));
        let (a, b) = (lamp(beat), lamp(-beat));
        for piece in [self.deck, self.tree, self.skyline] {
            piece.tint(a, b).draw(clock, view, queue);
        }
        self.train.iter().for_each(|car| car.draw(clock, view, queue));
        let glow = |at: Vec3, size: f32, color: Rgb| Sprite::new(SpriteShape::Glow, at, size, Vec3::ZERO, 0.0, color);
        for (piece, bulbs) in [self.deck, self.tree].iter().zip(&self.bulbs) {
            for &(at, color, first) in bulbs {
                let on = ramp(-0.5, 0.5, if first { beat } else { -beat });
                let color = color.alpha(mix(20.0, 90.0, on) as u8);
                let place = piece.pos + at * piece.scale;
                // Those round the stand light the snow, where an upright halo would be cut off
                queue.sprites.push(if at.y < 0.0 {
                    Sprite::flat(SpriteShape::Glow, place.with_y(STAGE.y - SNOW), POOL, Vec3::Y, 0.0, color)
                } else {
                    glow(place, HALO, color)
                });
            }
        }
        let t = clock.rem_euclid(PASS_SECONDS + REST_SECONDS) / PASS_SECONDS;
        if t < 1.0 {
            let way = PASS[1] - PASS[0];
            let at = STAGE + PASS[0] + way * t + Vec3::Y * 2.0 * wave(t * 2.0);
            let turn = Quat::from_rotation_y(FRAC_PI_2 - 0.2) * Quat::from_rotation_x(-0.16 - 0.12 * wave(t * 2.0 + 0.25));
            queue.push(models.of(Scene::Christmas)[Kind::Sleigh as usize].far, Affine3A::from_scale_rotation_translation(Vec3::splat(1.5), turn, at), WHITE, WHITE);
        }
        queue.sprites.push(glow(STAGE + MOON, 21.0, Rgb::hex(0xffe9b0).alpha(50)));
        let star = self.tree.pos + STAR * self.tree.scale;
        let warm = Rgb::hex(0xffc860);
        queue.sprites.push(glow(star, 1.1 + 0.08 * wave(clock * 0.7), warm.alpha(90)));
    }
}
