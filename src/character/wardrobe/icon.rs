use super::hats::{HATS, Under};
use super::{Outfit, Wardrobe, Wear};
use crate::character::rig::{Part, Parts, Pose, STUD};
use crate::core::Rgb;
use crate::render::{Queue, View};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::PI;

const FOV: f32 = 0.42;
// Room left round the item
const MARGIN: f32 = 1.08;
const SKIN: Rgb = Rgb::hex(0xf6c49a);

// Looks at a ball of `reach` round `middle`, both in studs, from a turn and a height in radians
fn frame(at: &Affine3A, middle: Vec3, reach: f32, turn: f32, high: f32) -> View {
    let target = at.transform_point3(middle);
    let away = reach * STUD * MARGIN / (FOV * 0.5).sin();
    let eye = target + Quat::from_rotation_y(turn) * Quat::from_rotation_x(-high) * Vec3::Z * away;
    View { eye, target, up: Vec3::Y, fov: FOV, focus: target, time: 0.0 }
}

impl Wardrobe {
    // Queues one item for its thumbnail in the menus and says where to look at it from
    pub fn icon(&self, slot: usize, item: u8, a: Rgb, b: Rgb, queue: &mut Queue) -> View {
        let mut outfit = Outfit { skin: SKIN, ..Outfit::default() };
        if let Some(worn) = outfit.items.get_mut(slot) {
            *worn = item;
            outfit.colors[slot] = [a, b];
        }
        let mut pose = Pose::default();
        pose.joints[Part::RightArm as usize] = Quat::from_rotation_z(-0.16);
        pose.joints[Part::LeftArm as usize] = Quat::from_rotation_z(0.16);
        let parts: Parts = pose.solve(Affine3A::IDENTITY);
        let [torso, head, right_arm, _, right_leg, left_leg] = &parts;
        let at = |wear: Wear| slot == wear as usize;
        if at(Wear::Face) {
            self.head(&outfit, head, queue);
            self.face(&outfit, head, queue);
            frame(head, Vec3::ZERO, 0.82, 0.3, 0.1)
        } else if at(Wear::Hair) {
            self.head(&outfit, head, queue);
            outfit.items[Wear::Hat as usize] = 0;
            self.hair(&outfit, head, queue);
            let (middle, reach) = self.hair[outfit.item(Wear::Hair, self.hair.len())].bounds;
            frame(head, middle * 0.8, reach.max(0.86), 0.6, 0.2)
        } else if at(Wear::Hat) {
            let hat = outfit.item(Wear::Hat, HATS.len());
            if HATS[hat].2 == Under::Covered {
                self.head(&outfit, head, queue);
            }
            self.hat(&outfit, head, queue);
            let (middle, reach) = self.hats[hat].bounds;
            frame(head, middle, reach, 0.5, 0.24)
        } else if at(Wear::Shirt) {
            self.shirt(&outfit, &parts, queue);
            frame(torso, Vec3::new(0.0, 0.02, 0.0), 1.72, 0.42, 0.16)
        } else if at(Wear::Pants) {
            self.legs(&outfit, &parts, true, queue);
            frame(torso, Vec3::new(0.0, -1.84, 0.0), 1.36, 0.5, 0.18)
        } else if at(Wear::Shoes) {
            self.shoes(&outfit, right_leg, queue);
            self.shoes(&outfit, left_leg, queue);
            frame(torso, Vec3::new(0.0, -2.6, 0.2), 1.12, 0.62, 0.42)
        } else if at(Wear::Back) {
            self.back(&outfit, torso, right_arm, [right_leg, left_leg], queue);
            let (middle, reach, turn) = self.back_frame(&outfit);
            frame(torso, middle, reach, turn, 0.2)
        } else {
            let trail = &self.trails[outfit.item(Wear::Trail, self.trails.len())];
            let [a, b] = outfit.colors[Wear::Trail as usize];
            queue.push(trail.mesh, *torso, a, b);
            frame(torso, trail.bounds.0, trail.bounds.1, 0.25, 0.1)
        }
    }

    fn back_frame(&self, outfit: &Outfit) -> (Vec3, f32, f32) {
        use super::backs::{BACKS, Hang};
        let item = outfit.item(Wear::Back, BACKS.len());
        let (middle, reach) = self.backs[item].bounds;
        match BACKS[item].2 {
            Hang::Fixed => (middle, reach, PI - 0.6),
            Hang::Cape => (middle + Vec3::new(0.0, 0.92, -0.5), reach, PI - 0.5),
            Hang::Wings => (Vec3::new(0.0, 0.3 + middle.y, -0.8), 1.95, PI - 0.25),
            Hang::Key => (Vec3::new(0.0, 0.1, -0.85), reach * 1.15, PI - 0.7),
            Hang::Balloons => (Vec3::new(0.0, 1.62, -0.95), reach, 0.3),
        }
    }
}
