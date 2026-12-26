use super::{Ground, Theme};
use super::audience::Audience;
use super::keepout::Keepout;
use super::models::{Kind, rides::POOL_RING, rides::STAND_DEPTH, rides::STAND_FRONT, rides::STAND_RISE};
use super::scenery::dress;
use super::thing::Thing;
use crate::character::Wardrobe;
use crate::core::{Rgb, Rng, color::WHITE};
use crate::course::Course;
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
const BEHIND: [(Kind, f32, f32, f32, f32); 11] = [
    (Kind::WheelStand, 0.42, 112.0, 0.0, 1.25),
    (Kind::BeaconIsle, -0.4, 116.0, 0.0, 1.2),
    (Kind::Corkscrew, -0.95, 108.0, 0.0, 1.0),
    (Kind::Boat, 0.02, 96.0, 0.0, 1.5),
    (Kind::Unicorn, 0.92, 96.0, 0.0, 4.0),
    (Kind::Duck, -1.45, 98.0, 0.0, 4.5),
    (Kind::Balloon, -0.2, 66.0, 34.0, 1.4),
    (Kind::Balloon, 0.27, 86.0, 46.0, 1.7),
    (Kind::Balloon, 0.75, 58.0, 30.0, 1.2),
    (Kind::Balloon, -0.75, 62.0, 40.0, 1.4),
    (Kind::Blimp, 0.05, 130.0, 58.0, 1.8),
];

// The pool everyone lands in, with its island, stands and crowd
#[derive(Default)]
pub struct Lagoon {
    pub audience: Audience,
}

impl Lagoon {
    pub fn build(&mut self, course: &Course, theme: &Theme, wardrobe: &Wardrobe, keepout: &Keepout, things: &mut Vec<Thing>) {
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
        // Rides on islands stand out at sea. A city has its own skyline there
        for (kind, turn, r, y, scale) in BEHIND.into_iter().filter(|b| theme.ground == Ground::Sea || b.3 > 0.0) {
            put(kind, turn, r, y, turn, scale, None);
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
