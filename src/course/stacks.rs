use super::{Lane, PropKind, PropSpot, Spot};
use crate::core::Rng;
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
    // What can stand on a tilted slide
    pub const LOOSE: [Shape; 2] = [Shape::Parade, Shape::Scatter];
}

const BLOCKS: [PropKind; 3] = [PropKind::Crate, PropKind::Barrel, PropKind::Present];
const ROUND: [PropKind; 4] = [PropKind::BeachBall, PropKind::Duck, PropKind::Ring, PropKind::BeachBall];

impl PropKind {
    // Metres wide and tall at a scale of 1, as the stacks are spaced
    pub fn size(self) -> (f32, f32) {
        match self {
            PropKind::Ring => (1.2, 0.4),
            PropKind::Pin => (0.45, 1.2),
            PropKind::Barrel => (0.9, 1.1),
            _ => (1.0, 1.0),
        }
    }
}

struct Put<'a> {
    props: &'a mut Vec<PropSpot>,
    lane: &'a Lane,
    at: Spot,
}

impl Put<'_> {
    // `x` across, `ahead` along from the stack's middle, `floor` storeys up
    fn put(&mut self, kind: PropKind, x: f32, ahead: f32, floor: usize, turn: f32) {
        let spot = Spot { lane: self.at.lane, s: self.at.s + ahead, x };
        let f = self.lane.frame(spot.s);
        let up = if floor > 0 { f.up * floor as f32 * kind.size().1 } else { Vec3::ZERO };
        self.props.push(PropSpot { kind, pos: f.point(x) + up, yaw: f.tangent.x.atan2(f.tangent.z) + turn, scale: 1.0, spot });
    }
}

// Things to crash through around `at`, against the `side` of the slide so the other stays open
pub fn stack(props: &mut Vec<PropSpot>, lane: &Lane, at: Spot, side: f32, shape: Shape, rng: &mut Rng) {
    let flat = lane.frame(at.s).flat;
    let block = BLOCKS[rng.below(BLOCKS.len())];
    let round = ROUND[rng.below(ROUND.len())];
    let wide = block.size().0 + 0.12;
    let edge = side * (flat + 0.9);
    let mut put = Put { props, lane, at };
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
            for row in 0..3 {
                for i in 0..=row {
                    put.put(PropKind::Pin, edge * 0.45 + (i as f32 - row as f32 * 0.5) * 0.85, row as f32 * 0.8, 0, 0.0);
                }
            }
        }
        Shape::Parade => {
            for i in 0..4 {
                put.put(PropKind::Duck, edge * 0.6, (i as f32 - 1.5) * 2.0, 0, rng.signed() * 0.15);
            }
        }
        Shape::Scatter => {
            for i in 0..4 {
                put.put(round, edge * [0.9, 0.25, 0.8, 0.3][i], (i as f32 - 1.5) * 2.4, 0, rng.signed() * 3.0);
            }
        }
    }
}
