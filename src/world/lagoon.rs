use super::audience::Audience;
use super::keepout::Keepout;
use super::models::{Kind, PARTY};
use super::piece::{Motion, Piece};
use super::thing::Thing;
use super::{Scene, Theme};
use crate::character::Wardrobe;
use crate::core::{Rgb, Rng, color::WHITE, wave};
use crate::course::Course;
use crate::render::{Library, Queue, Sprite, SpriteShape, View};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::TAU;

// The plaza round the water, as pool_deck in art/models/props/pool.py has it
pub const PLAZA: f32 = 47.6;
const DECKS: usize = 16;
const FLOOR: f32 = 0.6;
const SEEN: f32 = 130.0;

// Angles from straight ahead of the slide's end, and metres from the pool's middle
// The last two are beside the slide, for when the camera looks back at it
const STANDS: [(f32, f32); 6] = [(-0.58, 31.5), (0.58, 31.5), (-1.02, 31.5), (1.02, 31.5), (-2.3, 31.5), (2.3, 31.5)];
const SEATS: [(usize, f32); 4] = [(0, -3.4), (0, 3.0), (1, -0.4), (2, 2.4)];
// How the rows of pool_stand rise away from the water, in pool.py too
const STAND_RISE: f32 = 1.0;
const STAND_FRONT: f32 = 1.6;
const STAND_DEPTH: f32 = 1.5;
const DANCERS: [f32; 4] = [-6.0, -2.6, 2.4, 6.2];
// The middle two are straight ahead, where only small ones stay out of a long flight's way
const FLOATS: [(f32, f32); 8] =
    [(-1.9, 21.2), (-1.4, 21.4), (-0.9, 21.4), (-0.42, 22.4), (0.42, 22.4), (0.9, 21.4), (1.4, 21.4), (1.9, 21.2)];
const CHAIRS: [f32; 2] = [-1.5, 1.5];
const CORNERS: [(f32, f32); 6] = [(-1.4, 33.6), (-1.62, 32.5), (1.4, 33.6), (1.62, 32.5), (-0.12, 36.0), (0.12, 36.0)];
const POLES: usize = 14;
const POLE_RING: f32 = 42.5;
const PARADE: [(f32, f32, f32); 3] = [(-0.42, 62.0, 25.0), (0.36, 74.0, 34.0), (0.85, 58.0, 23.0)];
const ROPES: [f32; 2] = [-13.5, 13.5];
const ROPE_PARTS: usize = 11;
const ROPE_PART: f32 = 4.0;
// Half the width of the finish arch and how much bigger it is than the slide's gates
const ARCH_HALF: f32 = 8.4;
const ARCH_SCALE: f32 = 1.35;
const ARCH_RING: f32 = 31.5;
// Water arcs in from the edge of the pool
const JETS: usize = 10;
const JET_DROPS: usize = 11;
const JET_SECONDS: f32 = 1.15;
const JET_IN: f32 = 5.5;
const JET_UP: f32 = 7.5;

const RED: Rgb = Rgb::hex(0xf0393f);
const YELLOW: Rgb = Rgb::hex(0xffc81c);
const BLUE: Rgb = Rgb::hex(0x1f8bf0);
const GREEN: Rgb = Rgb::hex(0x27b560);
const PURPLE: Rgb = Rgb::hex(0x8a4bf0);
const PINK: Rgb = Rgb::hex(0xff6fb6);
const ORANGE: Rgb = Rgb::hex(0xff8a24);
const TEAL: Rgb = Rgb::hex(0x17bfb4);

#[derive(Clone, Copy)]
enum Float {
    Thing(Kind, f32),
    // From the library: its size, and how high its middle rides over the water
    Model(&'static str, f32, f32),
}

// What a world makes of the plaza
struct Look {
    // The tiles and lights, and the paving
    trim: Rgb,
    paving: Rgb,
    // The gates' steel and the globes on top
    arch: [Rgb; 2],
    cloth: [Rgb; 3],
    floats: &'static [Float],
    // What stands in the plaza's corners, and its size
    corners: [(&'static str, f32); 3],
    // Giant balloons, like those of a New York parade
    parade: [(&'static str, f32, Rgb, Rgb); 3],
}

fn look(scene: Scene) -> Look {
    use Float::*;
    match scene {
        Scene::NewYork => Look {
            trim: Rgb::hex(0x2f9cf4),
            paving: Rgb::hex(0xe8dccb),
            arch: [Rgb::hex(0x14724a), Rgb::hex(0x2fd06c)],
            cloth: [RED, BLUE, YELLOW],
            floats: &[Model("float_taxi", 1.0, 0.0), Model("prop_slice", 8.5, 0.15), Thing(Kind::Duck, 1.1), Thing(Kind::Flamingo, 1.1), Thing(Kind::Donut, 1.2)],
            corners: [("pool_lounger", 1.0), ("prop_hotdog_cart", 1.9), ("prop_hydrant", 2.2)],
            parade: [("prop_duck", 11.0, YELLOW, WHITE), ("mark_star", 4.6, WHITE, WHITE), ("prop_pretzel", 9.0, WHITE, WHITE)],
        },
        Scene::Christmas => Look {
            trim: Rgb::hex(0xffc84a),
            paving: Rgb::hex(0xf6faff),
            arch: [Rgb::hex(0xd8242f), Rgb::hex(0x2fd06c)],
            cloth: [RED, GREEN, RED],
            floats: &[Model("prop_present", 2.6, 0.7), Model("prop_bauble", 2.8, 0.8), Thing(Kind::Duck, 1.1), Model("prop_swim", 3.0, 0.2)],
            corners: [("prop_snowman", 2.0), ("prop_cane", 3.6), ("prop_present", 2.4)],
            parade: [("prop_ginger", 9.5, WHITE, WHITE), ("prop_snowman", 7.5, RED, WHITE), ("mark_star", 4.6, WHITE, WHITE)],
        },
        Scene::Coney => Look {
            trim: Rgb::hex(0x17c3d6),
            paving: Rgb::hex(0xe2b983),
            arch: [Rgb::hex(0x1f7bff), Rgb::hex(0xffd22e)],
            cloth: [TEAL, ORANGE, PINK],
            floats: &[Thing(Kind::Crocodile, 1.1), Thing(Kind::Flamingo, 1.1), Model("prop_hotdog", 5.0, 0.1), Thing(Kind::BeachBall, 0.8), Thing(Kind::Donut, 1.2)],
            corners: [("pool_lounger", 1.0), ("prop_icecream", 3.4), ("prop_popcorn", 2.2)],
            parade: [("prop_icecream", 9.0, PINK, WHITE), ("prop_duck", 11.0, YELLOW, WHITE), ("prop_ball", 9.0, RED, BLUE)],
        },
        Scene::Broadway => Look {
            trim: Rgb::hex(0xff5fd2),
            paving: Rgb::hex(0x7a6cc8),
            arch: [Rgb::hex(0x6a35e0), Rgb::hex(0xffb52e)],
            cloth: [PURPLE, PINK, BLUE],
            floats: &[Thing(Kind::Unicorn, 1.1), Model("prop_hat", 3.6, 0.6), Thing(Kind::Donut, 1.2), Model("prop_swim", 3.0, 0.2)],
            corners: [("prop_spotlight", 2.8), ("prop_drum", 2.2), ("prop_popcorn", 2.4)],
            parade: [("prop_hat", 10.0, PINK, WHITE), ("mark_star", 4.8, WHITE, WHITE), ("prop_drum", 8.0, RED, WHITE)],
        },
        Scene::Park => Look {
            trim: Rgb::hex(0x7fd04a),
            paving: Rgb::hex(0xe6cfa6),
            arch: [Rgb::hex(0x2c7a3f), Rgb::hex(0xff9a2e)],
            cloth: [ORANGE, GREEN, YELLOW],
            floats: &[Thing(Kind::Duck, 1.1), Model("prop_pumpkin", 3.0, 0.6), Thing(Kind::Unicorn, 1.1), Thing(Kind::BeachBall, 0.8)],
            corners: [("pool_lounger", 1.0), ("prop_basket", 2.2), ("prop_leaves", 3.2)],
            parade: [("prop_pumpkin", 10.0, WHITE, WHITE), ("prop_duck", 11.0, YELLOW, WHITE), ("prop_leaf", 24.0, RED, WHITE)],
        },
    }
}

// The pool everyone lands in, sunk in a plaza with flags, fountains, stands and a crowd
#[derive(Default)]
pub struct Lagoon {
    pub audience: Audience,
    pool: Vec3,
    flags: Vec<Piece>,
    // Where each comes out of the pool's edge, and its way in
    jets: Vec<(Vec3, Vec3)>,
}

impl Lagoon {
    #[allow(clippy::too_many_arguments)]
    pub fn build(
        &mut self,
        course: &Course,
        theme: &Theme,
        wardrobe: &Wardrobe,
        library: &Library,
        keepout: &Keepout,
        things: &mut Vec<Thing>,
        pieces: &mut Vec<Piece>,
    ) {
        self.pool = course.pool;
        self.audience.gather(course.pool);
        self.flags.clear();
        self.jets.clear();
        if course.hole.is_some() {
            return;
        }
        let pool = course.pool;
        let end = course.lanes.iter().filter(|l| l.exits.is_empty()).find_map(|l| l.frames.last());
        let ahead = end.map_or(Vec3::NEG_Z, |f| (pool - f.pos).with_y(0.0).normalize_or(f.tangent.with_y(0.0).normalize_or(Vec3::NEG_Z)));
        let yaw = (-ahead.x).atan2(-ahead.z);
        // `turn` runs round the pool from straight ahead, and what stands there faces the middle
        let around = |turn: f32, r: f32, y: f32| pool + Quat::from_rotation_y(yaw - turn) * Vec3::new(0.0, y, -r);
        let piece = |name: &str, turn: f32, r: f32, y: f32| Piece::new(library, name, around(turn, r, y), yaw - turn);
        let clear = |p: &Piece| !keepout.blocked(&p.footprint()) && !keepout.veils(&p.footprint());
        let look = look(theme.scene);
        let mut rng = Rng::new(course.level as u64 + 8000);

        for i in 0..DECKS {
            pieces.push(Piece { sight: 260.0, ..piece("pool_deck", 0.0, 0.0, 0.0) }.tint(look.trim, look.paving).facing(yaw + i as f32 / DECKS as f32 * TAU));
        }
        for x in ROPES {
            pieces.extend((0..ROPE_PARTS).map(|i| {
                let along = (i as f32 - (ROPE_PARTS - 1) as f32 * 0.5) * ROPE_PART;
                Piece::new(library, "pool_rope", pool + Quat::from_rotation_y(yaw) * Vec3::new(x, 0.0, along), yaw)
            }));
        }
        let [frame, globe] = look.arch;
        let on_arch = |name: &str, x: f32, y: f32, z: f32, scale: Vec3| {
            let at = around(0.0, ARCH_RING, FLOOR) + Quat::from_rotation_y(yaw) * Vec3::new(x, y, z);
            Piece { scale, ..Piece::new(library, name, at, yaw) }.tint(frame, globe)
        };
        let size = Vec3::splat(ARCH_SCALE);
        pieces.push(on_arch("gate_tower", -ARCH_HALF, 0.0, 0.0, size));
        pieces.push(on_arch("gate_tower", ARCH_HALF, 0.0, 0.0, size));
        pieces.push(on_arch("gate_girder", 0.0, 7.6, 0.0, size.with_x(ARCH_HALF)));
        pieces.push(on_arch("gate_finish", 0.0, 7.6, 0.75, Vec3::splat(1.5)));

        for (i, (turn, r)) in STANDS.into_iter().enumerate() {
            let stand = piece("pool_stand", turn, r, FLOOR).tint(look.cloth[i % 3], WHITE);
            if !clear(&stand) {
                continue;
            }
            pieces.push(stand);
            let turned = Quat::from_rotation_y(stand.yaw);
            let at = Affine3A::from_rotation_translation(turned, stand.pos);
            for (row, x) in SEATS {
                let seat = Vec3::new(x, 0.65 + row as f32 * STAND_RISE, STAND_FRONT - row as f32 * STAND_DEPTH);
                self.audience.join(at.transform_point3(seat), turned, course.level, wardrobe);
            }
        }
        let forward = Quat::from_rotation_y(yaw);
        for x in DANCERS {
            self.audience.join(around(0.0, 28.6, FLOOR) + forward * Vec3::X * x, forward, course.level, wardrobe);
        }
        pieces.extend(CHAIRS.map(|turn| piece("pool_chair", turn, 28.6, FLOOR)).into_iter().filter(clear));
        for (i, (turn, r)) in CORNERS.into_iter().enumerate() {
            let (name, scale) = look.corners[i % 3];
            let mut prop = piece(name, turn, r, FLOOR).sized(scale).tint(look.cloth[i % 3], WHITE);
            // Most have their origin in the middle
            prop.pos.y += pool.y + FLOOR - prop.footprint().low;
            pieces.extend(Some(prop).filter(clear));
        }
        for i in 0..POLES {
            let turn = (i as f32 + 0.5) / POLES as f32 * TAU;
            self.flags.extend(Some(piece("pool_flag", turn, POLE_RING, FLOOR).tint(look.cloth[i % 3], WHITE)).filter(clear));
            let (between, sagitta) = (turn + 0.5 / POLES as f32 * TAU, (0.5 / POLES as f32 * TAU).cos());
            pieces.extend(Some(piece("pool_lights", between, POLE_RING * sagitta, FLOOR).tint(look.trim, look.cloth[0])).filter(clear));
        }

        for (i, (turn, r)) in FLOATS.into_iter().enumerate() {
            let spin = i as f32 * 0.9 - 2.0;
            match look.floats[i % look.floats.len()] {
                Float::Thing(kind, scale) => {
                    let (a, b) = dress(kind, &mut rng);
                    let pos = around(turn, r, 0.0);
                    if !keepout.hits(kind, pos, scale) {
                        things.push(Thing::new(kind, pos, yaw - turn + spin, scale).tint(a, b));
                    }
                }
                Float::Model(name, scale, high) => {
                    let [a, b] = [look.cloth[i % 3], if i % 2 == 0 { WHITE } else { YELLOW }];
                    let float = piece(name, turn, r, high * scale * 0.5).sized(scale).tint(a, b).moving(Motion::Bob).facing(yaw - turn + spin * 0.4);
                    pieces.extend(Some(float).filter(|f| !keepout.blocked(&f.footprint())));
                }
            }
        }
        for ((name, scale, a, b), (turn, r, y)) in look.parade.into_iter().zip(PARADE) {
            let balloon = piece(name, turn, r, y).sized(scale).tint(a, b).moving(Motion::Bob);
            if clear(&balloon) {
                let string = Piece { scale: Vec3::new(0.05, y, 0.05), ..piece("steel_brace", turn, r, 0.0) };
                pieces.extend([balloon, string.tint(WHITE, WHITE)]);
            }
        }
        self.jets.extend((0..JETS).map(|i| {
            let turn = (i as f32 + 0.5) / JETS as f32 * TAU;
            let from = around(turn, 26.2, FLOOR);
            (from, (pool - from).with_y(0.0).normalize_or(Vec3::X))
        }));
    }

    pub fn draw(&self, clock: f32, view: &View, queue: &mut Queue) {
        if view.eye.distance(self.pool) > SEEN {
            return;
        }
        for (i, flag) in self.flags.iter().enumerate() {
            flag.facing(flag.yaw + 0.25 * wave(clock * 0.45 + i as f32 * 0.23) + 0.08 * wave(clock * 1.3 + i as f32 * 0.4)).draw(clock, view, queue);
        }
        for (i, (from, inward)) in self.jets.iter().enumerate() {
            for k in 0..JET_DROPS {
                let t = (clock / JET_SECONDS + (k as f32 + i as f32 * 0.37) / JET_DROPS as f32).fract() * JET_SECONDS;
                let at = *from + *inward * JET_IN * t + Vec3::Y * (JET_UP * t - 7.0 * t * t);
                let spread = t / JET_SECONDS;
                let color = Rgb::hex(0xeafaff).alpha((230.0 * (1.0 - spread * spread)) as u8);
                queue.sprites.push(Sprite::new(SpriteShape::Foam, at, 0.22 + 0.4 * spread, Vec3::ZERO, k as f32, color));
            }
        }
    }
}

fn dress(kind: Kind, rng: &mut Rng) -> (Rgb, Rgb) {
    let first = rng.below(PARTY.len());
    let (a, b) = (PARTY[first], PARTY[(first + 1 + rng.below(PARTY.len() - 1)) % PARTY.len()]);
    match kind {
        Kind::Duck => (PARTY[[0, 0, 5, 1][first % 4]], b),
        Kind::Flamingo => (Rgb::hex(0xff86bd), Rgb::hex(0xff5fa2)),
        Kind::Unicorn => (WHITE, Rgb::hex(0xffb3dc)),
        Kind::Crocodile => (Rgb::hex(0x4fcf5e), Rgb::hex(0x2ba84a)),
        Kind::Donut => (PARTY[[5, 5, 6][first % 3]], b),
        _ => (a, b),
    }
}
