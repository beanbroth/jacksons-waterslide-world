use crate::character::{Act, Drive, Outfit, Part, Parts, Puppet, STAND, WAVE_SECONDS, Wardrobe};
use crate::render::{Queue, View};
use crate::world::STAGE;
use glam::{Affine3A, Mat2, Vec2, Vec3};

// Dash in flat layers for the page to animate by itself while the game loads, for tools/still.mjs. The last
// one is only its shut eyes
pub const LAYERS: usize = 10;
// Moves recorded over one wave
const MOVES: usize = 32;
const STEPS: usize = 5;
// The picture is a square round this point over the stage, seen from in front
const EYE: Vec3 = Vec3::new(0.0, 1.05, 4.5);
const MIDDLE: Vec3 = Vec3::new(0.0, 1.0, 0.0);
const FOV: f32 = 0.62;
const AWAY: f32 = 100.0;
// From the back to the front, by place in `Parts`, with the three pieces of hanging hair between them
const PARTS: [Layer; LAYERS] = [
    Layer::Hair(0),
    Layer::Part(Part::Torso),
    Layer::Part(Part::RightLeg),
    Layer::Part(Part::LeftLeg),
    Layer::Part(Part::RightArm),
    Layer::Part(Part::LeftArm),
    Layer::Hair(1),
    Layer::Hair(2),
    Layer::Part(Part::Head),
    Layer::Lids,
];

#[derive(Clone, Copy)]
enum Layer {
    Hair(usize),
    Part(Part),
    Lids,
}

impl Layer {
    fn at(self, wardrobe: &Wardrobe, dash: &Outfit, parts: &Parts) -> Affine3A {
        match self {
            Self::Hair(i) => wardrobe.tresses(dash, &parts[Part::Head as usize], &parts[Part::Torso as usize])[i].map_or(Affine3A::IDENTITY, |t| t.1),
            Self::Part(part) => parts[part as usize],
            Self::Lids => parts[Part::Head as usize],
        }
    }
}

fn drive() -> Drive {
    let root = Affine3A::from_translation(STAGE + Vec3::Y * STAND);
    Drive { act: Act::Welcome, root, velocity: Vec3::ZERO, steer: 0.0, ground: STAGE, up: Vec3::Y }
}

fn view() -> View {
    View { eye: STAGE + EYE, target: STAGE + MIDDLE, up: Vec3::Y, fov: FOV, focus: STAGE, time: 0.0 }
}

pub fn layer(which: usize, wardrobe: &Wardrobe, dash: &Outfit, queue: &mut Queue) -> View {
    let mut puppet = Puppet::new(0);
    puppet.join(&drive(), 0.0);
    let parts = *puppet.parts();
    let layer = PARTS[which];
    let alone = |part: Part| {
        let mut parts = parts.map(|at| Affine3A::from_translation(Vec3::NEG_Y * AWAY) * at);
        parts[part as usize].translation.y += AWAY;
        parts
    };
    match layer {
        Layer::Hair(i) => {
            if let Some((mesh, at)) = wardrobe.tresses(dash, &parts[Part::Head as usize], &parts[Part::Torso as usize])[i] {
                let [a, b] = dash.colors[1];
                queue.push(mesh, at, a, b);
            }
        }
        Layer::Part(part) => wardrobe.dress(dash, &alone(part), queue),
        Layer::Lids => wardrobe.blink(dash, &parts, queue),
    }
    view()
}

// How each layer has moved from its picture at each moment of a wave, as the six numbers of a CSS matrix with lengths as
// shares of the picture
pub fn moves(wardrobe: &Wardrobe, dash: &Outfit) -> Vec<f32> {
    let mut puppet = Puppet::new(0);
    puppet.join(&drive(), 0.0);
    let eye = view().matrix(1.0);
    let flat = |at: Affine3A| {
        let point = |p: Vec3| {
            let p = eye.project_point3(at.transform_point3(p));
            Vec2::new(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5)
        };
        let middle = point(Vec3::ZERO);
        (Mat2::from_cols(point(Vec3::X) - middle, point(Vec3::Y) - middle), middle)
    };
    let first = PARTS.map(|layer| flat(layer.at(wardrobe, dash, puppet.parts())));
    let mut out = Vec::new();
    for _ in 0..MOVES {
        for (layer, (turn, middle)) in PARTS.iter().zip(first) {
            let (to, at) = flat(layer.at(wardrobe, dash, puppet.parts()));
            let by = to * turn.inverse();
            out.extend(by.to_cols_array());
            out.extend((at - by * middle).to_array());
        }
        (0..STEPS).for_each(|_| puppet.step(&drive(), WAVE_SECONDS / (MOVES * STEPS) as f32));
    }
    out
}
