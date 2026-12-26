use super::models::Fan;
use crate::character::{Act, Drive, Outfit, Puppet, STAND, Wardrobe};
use crate::render::{Queue, View};
use glam::{Affine3A, Quat, Vec3};

// Metres from the middle at which the crowd comes alive and is drawn
const AWAKE: f32 = 130.0;
const SEEN: f32 = 110.0;
// A real character has some 2,500 triangles, so only those right beside the camera are drawn as one
const REAL: f32 = 24.0;
// They go wild once the player is this near
const WILD: f32 = 45.0;
const ACT_SECONDS: f32 = 3.5;
pub const WILDLY: [Act; 3] = [Act::Cheer, Act::Dance, Act::Cheer];
const GENTLY: [Act; 3] = [Act::Cheer, Act::Wave, Act::Dance];

struct Spectator {
    root: Affine3A,
    puppet: Puppet,
    outfit: Outfit,
}

// People who cheer round the end of the slide
#[derive(Default)]
pub struct Audience {
    middle: Vec3,
    people: Vec<Spectator>,
    clock: f32,
}

impl Audience {
    // Sends everyone home, for a new crowd round `middle`
    pub fn gather(&mut self, middle: Vec3) {
        self.middle = middle;
        self.people.clear();
    }

    // One more with their soles at `at`, who faces +z before `turn`
    pub fn join(&mut self, at: Vec3, turn: Quat, level: u32, wardrobe: &Wardrobe) {
        let seed = self.people.len() as u32;
        self.invite(at, turn, wardrobe.random(level * 31 + seed));
    }

    pub fn invite(&mut self, at: Vec3, turn: Quat, outfit: Outfit) {
        let root = Affine3A::from_rotation_translation(turn, at + Vec3::Y * STAND);
        let mut puppet = Puppet::new(self.people.len() as u32);
        puppet.place(&drive(Act::Cheer, root));
        self.people.push(Spectator { root, puppet, outfit });
    }

    // `near` is what they do by turns once the player is close
    pub fn step(&mut self, player: Vec3, near: [Act; 3], dt: f32) {
        self.clock += dt;
        let far = player.distance(self.middle);
        if far > AWAKE {
            return;
        }
        for (i, s) in self.people.iter_mut().enumerate() {
            let turn = (self.clock / ACT_SECONDS + i as f32 * 0.37) as usize + i;
            let act = if far < WILD { near } else { GENTLY }[turn % 3];
            s.puppet.step(&drive(act, s.root), dt);
        }
    }

    pub fn draw(&self, view: &View, wardrobe: &Wardrobe, fan: &Fan, queue: &mut Queue) {
        if view.eye.distance(self.middle) > SEEN {
            return;
        }
        let ahead = (view.target - view.eye).normalize_or(Vec3::NEG_Z);
        for s in &self.people {
            let to = Vec3::from(s.root.translation) - view.eye;
            if ahead.dot(to) < 0.0 {
                continue;
            }
            if to.length_squared() < REAL * REAL {
                wardrobe.draw(&s.outfit, s.puppet.parts(), queue);
            } else {
                fan.draw(&s.outfit, s.puppet.parts(), queue);
            }
        }
    }
}

fn drive(act: Act, root: Affine3A) -> Drive {
    let ground = Vec3::from(root.translation) - Vec3::Y * STAND;
    Drive { act, root, velocity: Vec3::ZERO, steer: 0.0, ground, up: Vec3::Y }
}
