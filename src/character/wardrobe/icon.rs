use super::hair::{HAIR, Tuck};
use super::hats::{HATS, Under};
use super::pants::PANTS;
use super::shoes::SHOES;
use super::{Outfit, Wardrobe, Wear};
use crate::character::rig::{Part, Parts, Pose, STAND, STUD};
use crate::core::Rgb;
use crate::render::{Queue, View};
use glam::{Affine3A, Quat, Vec3};
use std::f32::consts::PI;

const FOV: f32 = 0.42;
// A whole person's middle and how far they reach from it, in studs
const WHOLE: (Vec3, f32) = (Vec3::new(0.0, -0.1, 0.0), 2.95);
// Room left round the item
const MARGIN: f32 = 1.08;
const SKIN: Rgb = Rgb::hex(0xffcf3f);

// Looks at a ball of `reach` round `middle`, both in studs, from a turn and a height in radians
fn frame(at: &Affine3A, middle: Vec3, reach: f32, turn: f32, high: f32) -> View {
    let target = at.transform_point3(middle);
    let away = reach * STUD * MARGIN / (FOV * 0.5).sin();
    let eye = target + Quat::from_rotation_y(turn) * Quat::from_rotation_x(-high) * Vec3::Z * away;
    View { eye, target, up: Vec3::Y, fov: FOV, focus: target, time: 0.0 }
}

// The smallest ball round an item and the head it is on
fn with_head((middle, reach): (Vec3, f32)) -> (Vec3, f32) {
    const HEAD: f32 = 0.82;
    let apart = middle.length();
    if apart + reach <= HEAD || reach == 0.0 {
        return (Vec3::ZERO, HEAD);
    }
    if apart + HEAD <= reach {
        return (middle, reach);
    }
    let whole = (apart + reach + HEAD) * 0.5;
    (middle * ((whole - HEAD) / apart), whole)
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
        let [torso, head, _, _, right_leg, left_leg] = &parts;
        let at = |wear: Wear| slot == wear as usize;
        if at(Wear::Face) {
            self.face(&outfit, head, queue);
            frame(head, Vec3::ZERO, 0.82, 0.3, 0.1)
        } else if at(Wear::Hair) {
            self.head(&outfit, head, queue);
            outfit.items[Wear::Hat as usize] = 0;
            self.hair(&outfit, head, queue);
            let hair = outfit.item(Wear::Hair, self.hair.len());
            let (middle, reach) = with_head(self.hair[hair].bounds);
            let turn = if HAIR[hair].2 == Tuck::Pony { 2.0 } else { 0.6 };
            frame(head, middle, reach, turn, 0.2)
        } else if at(Wear::Hat) {
            let hat = outfit.item(Wear::Hat, HATS.len());
            self.hat(&outfit, head, queue);
            // The ones with holes in look broken on nothing
            let (middle, reach) = if HATS[hat].2 == Under::Tucked {
                self.hats[hat].bounds
            } else {
                self.head(&outfit, head, queue);
                with_head(self.hats[hat].bounds)
            };
            frame(head, middle, reach, 0.5, if HATS[hat].2 == Under::Loose { 0.5 } else { 0.28 })
        } else if at(Wear::Shirt) {
            self.shirt(&outfit, &parts, queue);
            frame(torso, Vec3::new(0.0, 0.02, 0.0), 1.98, 0.42, 0.16)
        } else if at(Wear::Pants) {
            self.legs(&outfit, &parts, true, queue);
            let skirt = PANTS[outfit.item(Wear::Pants, PANTS.len())].waist.skirt();
            frame(torso, Vec3::new(0.0, -1.84, 0.0), if skirt { 1.62 } else { 1.36 }, 0.5, 0.18)
        } else if at(Wear::Shoes) {
            let shoe = outfit.item(Wear::Shoes, SHOES.len());
            for leg in [right_leg, left_leg] {
                if shoe == 0 {
                    self.put(&self.limb, *leg, [SKIN; 2], queue);
                }
                self.shoes(&outfit, leg, queue);
            }
            let (long, reach) = if SHOES[shoe].fins { (0.55, 1.5) } else { (0.2, 1.12) };
            frame(torso, Vec3::new(0.0, -2.6, long), reach, 0.62, 0.42)
        } else if at(Wear::Back) {
            // Turned round, so the sun is on the side that shows
            let parts: Parts = pose.solve(Affine3A::from_rotation_y(PI));
            let [torso, _, right_arm, _, right_leg, left_leg] = &parts;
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

    // Queues someone whole for a card in the menus. Everyone is drawn to the same scale, on the same floor
    pub fn portrait(&self, outfit: &Outfit, queue: &mut Queue) -> View {
        let mut pose = Pose::default();
        pose.joints[Part::RightArm as usize] = Quat::from_rotation_x(0.12);
        pose.joints[Part::LeftArm as usize] = Quat::from_rotation_x(-0.12);
        pose.joints[Part::Head as usize] = Quat::from_rotation_y(-0.12) * Quat::from_rotation_z(-0.06);
        let floor = Affine3A::from_translation(Vec3::NEG_Y * STAND);
        let parts = pose.solve(Affine3A::IDENTITY).map(|part| floor * Affine3A::from_scale(Vec3::splat(outfit.size)) * floor.inverse() * part);
        self.draw(outfit, &parts, queue);
        frame(&Affine3A::from_scale(Vec3::splat(STUD)), WHOLE.0, WHOLE.1, -0.3, 0.06)
    }

    fn back_frame(&self, outfit: &Outfit) -> (Vec3, f32, f32) {
        use super::backs::{BACKS, Hang};
        let item = outfit.item(Wear::Back, BACKS.len());
        let (middle, reach) = self.backs[item].bounds;
        match BACKS[item].hang {
            // Nothing worn still needs somewhere to look from
            Hang::Fixed => (middle, reach.max(0.8), 0.62),
            Hang::Cape => (middle + Vec3::new(0.0, 0.92, -0.5), reach, 0.45),
            Hang::Wings => (Vec3::new(0.0, 0.3 + middle.y, -0.8), 1.95, 0.25),
            Hang::Key => (Vec3::new(0.0, 0.1, -0.85), reach * 1.15, 0.7),
            Hang::Balloons => (Vec3::new(0.0, 1.62, -0.95), reach, PI + 0.3),
        }
    }
}
