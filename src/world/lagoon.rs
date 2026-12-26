use super::{Scene, Theme};
use super::audience::Audience;
use super::keepout::Keepout;
use super::models::{Kind, PARTY, rides::POOL_RING, rides::STAND_DEPTH, rides::STAND_FRONT, rides::STAND_RISE};
use super::piece::Piece;
use super::places::{LEAVES, STRIPES};
use super::thing::Thing;
use crate::character::Wardrobe;
use crate::core::{Rgb, Rng, color::WHITE};
use crate::course::Course;
use crate::render::Library;
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::TAU;

const BUOYS: usize = 26;
const RED: Rgb = Rgb::hex(0xf0393f);

// Angles from straight ahead of the slide's end, and metres from the pool's middle
// The last two are beside the slide, for when the camera looks back at it
const STANDS: [(f32, f32); 6] = [(-0.58, 31.5), (0.58, 31.5), (-1.02, 31.5), (1.02, 31.5), (-2.3, 31.5), (2.3, 31.5)];
const SEATS: [(usize, f32); 4] = [(0, -3.4), (0, 3.0), (1, -0.4), (2, 2.4)];
const DANCERS: [f32; 4] = [-6.0, -2.6, 2.4, 6.2];
const FLOATS: [(Kind, f32, f32, f32); 9] = [
    (Kind::Flamingo, -0.8, 21.0, 1.25),
    (Kind::Duck, 0.8, 21.0, 1.3),
    (Kind::Unicorn, 1.36, 20.5, 1.3),
    (Kind::Donut, -1.36, 20.5, 1.3),
    (Kind::BeachBall, 0.28, 23.0, 0.8),
    (Kind::Crocodile, -1.8, 19.5, 1.3),
    (Kind::Donut, 1.84, 20.0, 1.2),
    (Kind::BeachBall, -0.3, 23.0, 0.7),
    (Kind::Duck, -2.2, 21.0, 1.1),
];
const FLAGS: [f32; 6] = [-1.28, -0.8, -0.36, 0.36, 0.8, 1.28];
// What grows and stands on the shore round it, with the least and most of their size, their distance and height there
type Shore = &'static [(&'static str, (f32, f32), f32, f32)];
const BEACH: Shore = &[("umbrella", (1.3, 1.7), 41.5, 1.4), ("beach_chair", (1.6, 1.6), 40.0, 1.2), ("umbrella", (1.3, 1.7), 41.0, 1.4)];
const WOODS: Shore = &[("tree_round", (0.8, 1.1), 52.0, 3.5), ("tree_wide", (0.8, 1.1), 55.0, 3.4), ("tree_tall", (0.7, 1.0), 50.0, 3.5)];
const SNOWY: Shore = &[("snow_pine", (0.8, 1.2), 54.0, 3.4), ("gingerbread_house", (0.9, 1.1), 50.0, 3.5), ("snow_pine", (0.8, 1.2), 52.0, 3.5)];
const TREATS: Shore = &[("snowman", (1.0, 1.3), 42.0, 1.7), ("gift", (2.0, 3.0), 41.0, 1.4), ("candy_cane", (0.9, 1.1), 41.5, 1.5)];
const TENTS: Shore = &[("booth", (1.2, 1.2), 50.0, 3.5), ("big_top", (0.7, 0.8), 53.0, 3.5)];
const GREEN: [(u32, u32); 3] = [(0x7fc544, 0xa8d85a), (0x55b050, 0x7fc544), (0x9ccc48, 0xc4dc5a)];

// The pool everyone lands in, with its island, stands and crowd
#[derive(Default)]
pub struct Lagoon {
    pub audience: Audience,
}

impl Lagoon {
    pub fn build(&mut self, course: &Course, theme: &Theme, wardrobe: &Wardrobe, keepout: &Keepout, library: &Library, things: &mut Vec<Thing>, pieces: &mut Vec<Piece>) {
        let pool = course.pool;
        self.audience.gather(pool);
        if course.hole.is_some() {
            return;
        }
        let end = course.lanes.iter().filter(|l| l.exits.is_empty()).find_map(|l| l.frames.last());
        let ahead = end.map_or(Vec3::NEG_Z, |f| (pool - f.pos).with_y(0.0).normalize_or(f.tangent.with_y(0.0).normalize_or(Vec3::NEG_Z)));
        let yaw = (-ahead.x).atan2(-ahead.z);
        // `turn` runs round the pool from straight ahead, and what stands there faces the middle
        let around = |turn: f32, r: f32, y: f32| pool + Quat::from_rotation_y(yaw - turn) * Vec3::new(0.0, y, -r);
        let mut rng = Rng::new(course.level as u64 + 8000);

        let mut put = |kind: Kind, turn: f32, r: f32, y: f32, spin: f32, scale: f32, tint: Option<(Rgb, Rgb)>| {
            let pos = around(turn, r, y);
            let (a, b) = tint.unwrap_or_else(|| dress(kind, theme, &mut rng));
            if matches!(kind, Kind::Crescent | Kind::Ropes) || !(keepout.hits(kind, pos, scale) || keepout.hides(kind, pos, scale)) {
                things.push(Thing::new(kind, pos, yaw - turn + spin, scale).tint(a, b));
            }
        };
        put(Kind::Crescent, 0.0, 0.0, 0.0, 0.0, 1.0, None);
        put(Kind::Ropes, 0.0, 0.0, 0.0, 0.0, 1.0, None);
        put(Kind::Arch, 0.0, 31.0, 0.0, 0.0, 1.0, None);
        for (turn, r) in STANDS {
            put(Kind::Stand, turn, r, 0.0, 0.0, 1.0, None);
        }
        for i in 0..BUOYS {
            let turn = (i as f32 + 0.5) / BUOYS as f32 * TAU;
            put(Kind::Buoy, turn, POOL_RING, 0.0, 0.0, 1.0, Some((if i % 2 == 0 { RED } else { Rgb::hex(0xffc51f) }, WHITE)));
        }
        for (i, (kind, turn, r, scale)) in FLOATS.into_iter().enumerate() {
            put(kind, turn, r, 0.0, i as f32 * 0.9 - 2.0, scale, None);
        }
        for turn in FLAGS {
            put(Kind::Pennant, turn, 28.5, 10.0, turn.signum() * 1.4, 1.6, None);
        }
        let (back, front) = match theme.scene {
            Scene::Christmas => (SNOWY, TREATS),
            Scene::Coney => (TENTS, BEACH),
            _ => (WOODS, BEACH),
        };
        for (shore, count, span) in [(back, 13, 1.45), (front, 17, 1.5)] {
            for i in 0..count {
                let (name, size, r, y) = shore[i % shore.len()];
                let turn = (i as f32 / (count - 1) as f32 * 2.0 - 1.0) * span + rng.range(-0.04, 0.04);
                let (a, b) = match theme.scene {
                    Scene::NewYork | Scene::Broadway if shore == WOODS => GREEN[rng.below(GREEN.len())],
                    Scene::Park if shore == WOODS => LEAVES[rng.below(LEAVES.len())],
                    _ => STRIPES[rng.below(STRIPES.len())],
                };
                let at = around(turn, r + rng.range(-1.5, 1.5), y);
                let piece = Piece::new(library, name, at, yaw - turn).sized(rng.range(size.0, size.1)).tint(Rgb::hex(a), Rgb::hex(b));
                let print = piece.footprint();
                if !keepout.blocked(&print) && !keepout.veils(&print) {
                    pieces.push(piece);
                }
            }
        }

        let mut join = |at: Vec3, turn: f32| self.audience.join(at, Quat::from_rotation_y(yaw - turn), course.level, wardrobe);
        for (turn, r) in STANDS {
            let stand = Affine3A::from_rotation_translation(Quat::from_rotation_y(yaw - turn), around(turn, r, 0.0));
            for (row, x) in SEATS {
                let seat = Vec3::new(x, 0.65 + row as f32 * STAND_RISE, STAND_FRONT - row as f32 * STAND_DEPTH);
                join(stand.transform_point3(seat), turn);
            }
        }
        for x in DANCERS {
            join(around(0.0, 29.0, 0.75) + Quat::from_rotation_y(yaw) * Vec3::X * x, 0.0);
        }
    }
}

// The colours an instance of a kind takes
fn dress(kind: Kind, theme: &Theme, rng: &mut Rng) -> (Rgb, Rgb) {
    let first = rng.below(PARTY.len());
    let (a, b) = (PARTY[first], PARTY[(first + 1 + rng.below(PARTY.len() - 1)) % PARTY.len()]);
    match kind {
        Kind::Crescent => (a, theme.shallows),
        Kind::Duck => (PARTY[[0, 0, 5, 1][first % 4]], b),
        Kind::Flamingo => (Rgb::hex(0xff86bd), Rgb::hex(0xff5fa2)),
        Kind::Unicorn => (WHITE, Rgb::hex(0xffb3dc)),
        Kind::Crocodile => (Rgb::hex(0x4fcf5e), Rgb::hex(0x2ba84a)),
        Kind::Donut => (PARTY[[5, 5, 6][first % 3]], b),
        _ => (a, b),
    }
}
