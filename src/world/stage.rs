use super::piece::Piece;
use super::{Ground, Scene, Theme};
use crate::core::{Rgb, color::WHITE, mix, ramp, wave};
use crate::render::{Library, Queue, Sprite, SpriteShape, View};
use glam::Vec3;

// Where the character stands on the title and wardrobe screens, facing +z, out of sight of any slide
pub const STAGE: Vec3 = Vec3::new(0.0, 48.0, 4000.0);

// Where the camera stands and what it looks at, from the stage, and where the tree goes. The menu's column takes the left
// of a wide screen and the bottom of a tall one
struct Shot {
    eye: Vec3,
    target: Vec3,
    tree: Vec3,
}
const WIDE: Shot = Shot { eye: Vec3::new(-1.1, 1.25, 4.9), target: Vec3::new(-1.1, 1.2, 0.0), tree: Vec3::new(2.35, -0.17, -2.1) };
const TALL: Shot = Shot { eye: Vec3::new(0.12, 0.95, 7.2), target: Vec3::new(0.12, -0.1, 0.0), tree: Vec3::new(1.15, -0.17, -2.3) };
// Closer, with room over the head for what Dash says
const WIDE_HELLO: Shot = Shot { eye: Vec3::new(-0.8, 1.3, 4.5), target: Vec3::new(-0.8, 1.2, 0.0), ..WIDE };
const TALL_HELLO: Shot = Shot { eye: Vec3::new(0.15, 1.2, 6.4), target: Vec3::new(0.15, 1.45, 0.0), ..TALL };
const FOV: f32 = 0.75;

const STAR: Vec3 = Vec3::new(0.0, 4.54, 0.0);
// Turns a second the lights take to go from one half to the other, and the least they glow
const TWINKLE: f32 = 0.45;
const DIM: f32 = 0.42;

pub fn theme() -> Theme {
    Theme {
        name: "HOME",
        scene: Scene::Christmas,
        sun_direction: Vec3::new(-0.5, 0.55, 0.62).normalize(),
        sun: Rgb::hex(0xffe0c4),
        sky: Rgb::hex(0x3f5cc0),
        horizon: Rgb::hex(0xffb896),
        bounce: Rgb::hex(0xb7a8e6),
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
}

impl Stage {
    pub fn new(library: &Library) -> Self {
        let piece = |name| Piece::new(library, name, STAGE, 0.0);
        Self { deck: piece("stage_deck"), tree: piece("stage_tree"), skyline: piece("stage_skyline") }
    }

    // Sets the scene for a screen `aspect` times as wide as high. Returns the eye, what it looks at and how much it sees
    pub fn frame(&mut self, aspect: f32, hello: bool, clock: f32) -> (Vec3, Vec3, f32) {
        let shot = match (aspect > 1.0, hello) {
            (true, false) => WIDE,
            (true, true) => WIDE_HELLO,
            (false, false) => TALL,
            (false, true) => TALL_HELLO,
        };
        self.tree.pos = STAGE + shot.tree;
        let drift = Vec3::new(0.12 * wave(clock * 0.05), 0.05 * wave(clock * 0.08), 0.0);
        (STAGE + shot.eye + drift, STAGE + shot.target, FOV)
    }

    pub fn draw(&self, clock: f32, view: &View, queue: &mut Queue) {
        let beat = wave(clock * TWINKLE);
        let lamp = |on: f32| WHITE.scale(mix(DIM, 1.0, ramp(-0.5, 0.5, on)));
        let (a, b) = (lamp(beat), lamp(-beat));
        for piece in [self.deck, self.tree, self.skyline] {
            piece.tint(a, b).draw(clock, view, queue);
        }
        let star = self.tree.pos + STAR;
        let warm = Rgb::hex(0xffc860);
        queue.sprites.push(Sprite::new(SpriteShape::Glow, star, 1.1 + 0.08 * wave(clock * 0.7), Vec3::ZERO, 0.0, warm.alpha(90)));
    }
}
