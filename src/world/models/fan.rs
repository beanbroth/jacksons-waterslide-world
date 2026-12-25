use super::kit::{Kit, slab, spot};
use super::look::shiny;
use crate::character::{Outfit, Parts, wardrobe::Wear};
use crate::render::{MeshId, Meshes, Paint, Queue};
use glam::{Affine3A, Vec3};

const A: Paint = Paint::A.gloss(0.25);
const B: Paint = Paint::B.gloss(0.25);
const INK: Paint = shiny(0x1b1a20);

// A cut-out of a character for the crowd: the same shape and colours in a tenth of the triangles
pub struct Fan {
    head: MeshId,
    torso: MeshId,
    limb: MeshId,
}

impl Fan {
    pub fn new(meshes: &mut Meshes) -> Self {
        let mut add = |build: fn(&mut Kit)| {
            let mut b = Kit::new(false);
            build(&mut b);
            meshes.add(b.done())
        };
        Self { head: add(head), torso: add(torso), limb: add(limb) }
    }

    pub fn draw(&self, outfit: &Outfit, parts: &Parts, queue: &mut Queue) {
        let main = |slot: Wear| outfit.colors[slot as usize][0];
        let top = main(if outfit.items[Wear::Hat as usize] > 0 { Wear::Hat } else { Wear::Hair });
        let [torso, head, arms @ .., right_leg, left_leg] = parts;
        queue.push(self.head, *head, outfit.skin, top);
        queue.push(self.torso, *torso, main(Wear::Shirt), main(Wear::Pants));
        for arm in arms {
            queue.push(self.limb, *arm, main(Wear::Shirt), outfit.skin);
        }
        for leg in [right_leg, left_leg] {
            queue.push(self.limb, *leg, main(Wear::Pants), outfit.skin);
        }
    }
}

fn head(b: &mut Kit) {
    b.at(Affine3A::IDENTITY).paint(A).lathe(&[(0.46, -0.6), (0.63, -0.4), (0.63, 0.4), (0.46, 0.6)], 8);
    b.paint(B).lathe(&[(0.68, 0.22), (0.68, 0.45), (0.4, 0.72), (0.0, 0.78)], 8);
    b.at(spot(0.0, 0.0, 0.6)).paint(INK);
    for x in [-0.2, 0.2] {
        b.flat_polygon(&[Vec3::new(x - 0.07, -0.08, 0.0), Vec3::new(x + 0.07, -0.08, 0.0), Vec3::new(x + 0.07, 0.16, 0.0), Vec3::new(x - 0.07, 0.16, 0.0)]);
    }
    b.flat_polygon(&[Vec3::new(-0.12, -0.34, 0.0), Vec3::new(0.12, -0.34, 0.0), Vec3::new(0.24, -0.2, 0.0), Vec3::new(-0.24, -0.2, 0.0)]);
}

fn torso(b: &mut Kit) {
    b.paint(A);
    slab(b, Affine3A::IDENTITY, [0.0, 0.2, 0.0], [1.96, 1.6, 0.96]);
    b.paint(B);
    slab(b, Affine3A::IDENTITY, [0.0, -0.8, 0.0], [1.98, 0.4, 0.98]);
}

fn limb(b: &mut Kit) {
    b.paint(A);
    slab(b, Affine3A::IDENTITY, [0.0, 0.45, 0.0], [0.98, 1.1, 0.98]);
    b.paint(B);
    slab(b, Affine3A::IDENTITY, [0.0, -0.55, 0.0], [0.92, 0.9, 0.92]);
}
