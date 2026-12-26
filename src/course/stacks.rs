use super::{Lane, PropKind, PropSpot, Spot};
use crate::core::Rng;
use crate::world::{Scene, Theme, WORLDS};
use glam::Vec3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Row,
    Pyramid,
    Tower,
    Wall,
    Pins,
    Parade,
    Scatter,
}

impl Shape {
    pub const STACKED: [Shape; 6] = [Shape::Row, Shape::Pyramid, Shape::Tower, Shape::Wall, Shape::Pins, Shape::Pyramid];
    pub const LOOSE: [Shape; 2] = [Shape::Parade, Shape::Scatter];
}

// What a level's stacks are made of. Few kinds, as each is a draw call
pub struct Cast {
    blocks: &'static [PropKind],
    round: &'static [PropKind],
    pins: PropKind,
    parade: &'static [PropKind],
}

impl Cast {
    // Every other time round the worlds has another
    pub fn of(level: u32) -> Self {
        use PropKind::*;
        let first = (level.saturating_sub(1) / WORLDS.len() as u32).is_multiple_of(2);
        let (blocks, round, pins, parade): (&[_], &[_], _, &[_]) = match (Theme::of(level).scene, first) {
            (Scene::NewYork, true) => (&[TaxiBarrel, Pizza], &[Pretzel], Cone, &[Hydrant, Cart]),
            (Scene::NewYork, false) => (&[TaxiBarrel, Letter], &[Bagel, HotDog], Sign, &[Hydrant]),
            (Scene::Christmas, true) => (&[Present], &[Bauble], CandyCane, &[Snowman]),
            (Scene::Christmas, false) => (&[Present], &[Bauble], Gingerbread, &[Snowman]),
            (Scene::Coney, true) => (&[Popcorn, Crate], &[BeachBall, Ring], IceCream, &[Duck]),
            (Scene::Coney, false) => (&[Popcorn, Crate], &[HotDog, BeachBall], IceCream, &[Duck]),
            (Scene::Broadway, true) => (&[Letter, Drum], &[TopHat], Pin, &[Spotlight]),
            (Scene::Broadway, false) => (&[Letter, Popcorn], &[TopHat], Pin, &[Spotlight]),
            (Scene::Park, _) => (&[Basket, Barrel], &[Pumpkin], Pumpkin, &[Leaves]),
        };
        Self { blocks, round, pins, parade }
    }
}

// What bounces on a level's giant trampoline and lies on the ramp to it: only kinds that stay whole
pub fn bouncers(level: u32) -> [PropKind; 3] {
    use PropKind::*;
    match Theme::of(level).scene {
        Scene::NewYork => [BeachBall, Pretzel, Bagel],
        Scene::Christmas => [BeachBall, Bauble, Duck],
        Scene::Coney => [BeachBall, Duck, Ring],
        Scene::Broadway => [BeachBall, TopHat, Drum],
        Scene::Park => [BeachBall, Pumpkin, Duck],
    }
}

impl PropKind {
    // Metres wide and tall at a scale of 1, as the stacks are spaced
    pub fn size(self) -> (f32, f32) {
        match self {
            PropKind::Ring => (1.2, 0.4),
            PropKind::Pin => (0.45, 1.2),
            PropKind::Barrel | PropKind::TaxiBarrel => (0.9, 1.06),
            PropKind::Pizza => (1.12, 0.93),
            PropKind::Basket => (1.15, 0.6),
            PropKind::Drum => (1.0, 0.86),
            PropKind::Pumpkin => (1.05, 0.7),
            PropKind::Cart => (2.6, 2.5),
            PropKind::Leaves => (1.6, 0.5),
            PropKind::Sign => (1.3, 1.9),
            PropKind::Gingerbread => (1.0, 1.2),
            _ => (1.0, 1.0),
        }
    }
}

struct Put<'a> {
    props: &'a mut Vec<PropSpot>,
    lane: &'a Lane,
    at: Spot,
    // Where a row starts, as seen by the riders coming at it, and how far apart things in it stand
    left: f32,
    apart: f32,
}

impl Put<'_> {
    // `x` across and `ahead` along from the stack's middle, `floor` storeys up
    fn put(&mut self, kind: PropKind, x: f32, ahead: f32, floor: usize, turn: f32) {
        let spot = Spot { lane: self.at.lane, s: self.at.s + ahead, x: self.at.x + x };
        let f = self.lane.frame(spot.s);
        let up = if floor > 0 { f.up * floor as f32 * kind.size().1 } else { Vec3::ZERO };
        let look = if kind == PropKind::Letter { ((x - self.left) / self.apart + 0.01).floor().rem_euclid(3.0) as usize } else { self.props.len() };
        self.props.push(PropSpot { kind, pos: f.point(spot.x) + up, yaw: f.tangent.x.atan2(f.tangent.z) + turn, scale: 1.0, spot, look });
    }
}

pub fn stack(props: &mut Vec<PropSpot>, lane: &Lane, at: Spot, side: f32, shape: Shape, cast: &Cast, rng: &mut Rng) {
    let flat = lane.frame(at.s).flat;
    let block = cast.blocks[rng.below(cast.blocks.len())];
    let round = cast.round[rng.below(cast.round.len())];
    let marcher = cast.parade[rng.below(cast.parade.len())];
    let wide = block.size().0 + 0.12;
    let edge = side * (flat + 0.9);
    let left = edge.min(edge - side * wide * 2.0);
    let mut put = Put { props, lane, at, left, apart: wide };
    match shape {
        Shape::Row => {
            for i in 0..3 {
                put.put(if i % 2 == 0 { block } else { round }, edge - side * 1.2 * i as f32, 0.0, 0, rng.signed() * 0.2);
            }
        }
        Shape::Pyramid => {
            for floor in 0..3 {
                for i in 0..3 - floor {
                    let x = edge - side * wide * (i as f32 + floor as f32 * 0.5);
                    put.put(block, x, 0.0, floor, rng.signed() * 0.12);
                }
            }
        }
        Shape::Tower => {
            for (i, high) in [3, 2].into_iter().enumerate() {
                for floor in 0..high {
                    put.put(block, edge - side * (0.3 + 1.3 * i as f32), i as f32 * 0.5, floor, rng.signed() * 0.25);
                }
            }
        }
        Shape::Wall => {
            let count = ((flat + 0.9) * 2.0 / wide).floor() as usize + 1;
            let gap = rng.below(count - 1);
            for i in (0..count).filter(|i| *i != gap && *i != gap + 1) {
                for floor in 0..2 {
                    put.put(block, (i as f32 - (count - 1) as f32 * 0.5) * wide, 0.0, floor, rng.signed() * 0.1);
                }
            }
        }
        Shape::Pins => {
            let apart = (cast.pins.size().0 * 1.1).max(0.85);
            for row in 0..3 {
                for i in 0..=row {
                    put.put(cast.pins, edge * 0.45 + (i as f32 - row as f32 * 0.5) * apart, row as f32 * apart, 0, 0.0);
                }
            }
        }
        Shape::Parade => {
            let apart = (marcher.size().0 * 1.25).max(2.0);
            let count = (8.0 / apart).round() as usize;
            for i in 0..count {
                put.put(marcher, edge * 0.6, (i as f32 - (count - 1) as f32 * 0.5) * apart, 0, rng.signed() * 0.15);
            }
        }
        Shape::Scatter => {
            for i in 0..4 {
                put.put(round, edge * [0.9, 0.25, 0.8, 0.3][i], (i as f32 - 1.5) * 2.4, 0, rng.signed() * 3.0);
            }
        }
    }
}
