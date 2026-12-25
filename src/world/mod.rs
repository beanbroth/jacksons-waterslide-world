mod footprint;
mod keepout;
mod lagoon;
mod land;
mod models;
mod piece;
mod places;
mod scenery;
mod stage;
mod theme;
mod thing;

pub use land::{Ground, LandMap};
pub use theme::{Scene, Theme, WORLDS};

use crate::character::Wardrobe;
use crate::course::Course;
use crate::render::{Library, Meshes, Queue, View};
use glam::Vec3;
use keepout::Keepout;
use lagoon::Lagoon;
use models::{Fan, Models};
use piece::Piece;
use places::Plot;
use thing::Thing;

// The scenery round the slide, the lagoon at its end and the little stage the title screen and wardrobe use
pub struct World {
    models: Models,
    theme: Theme,
    clock: f32,
    things: Vec<Thing>,
    pieces: Vec<Piece>,
    stage: Vec<Thing>,
    lagoon: Lagoon,
    pub land: LandMap,
    fan: Fan,
}

// Where the character stands on the title and wardrobe screens, facing +z: over open sea, out of sight of any slide
pub const STAGE: Vec3 = Vec3::new(0.0, 48.0, 4000.0);

impl World {
    pub fn new(meshes: &mut Meshes) -> Self {
        Self {
            models: Models::new(meshes),
            theme: Theme::of(1),
            clock: 0.0,
            things: Vec::new(),
            pieces: Vec::new(),
            stage: Vec::new(),
            lagoon: Lagoon::default(),
            land: LandMap::default(),
            fan: Fan::new(meshes),
        }
    }

    pub fn build(&mut self, course: &Course, theme: &Theme, wardrobe: &Wardrobe, library: &Library) {
        self.theme = *theme;
        stage::build(theme, &mut self.stage);
        self.things.clear();
        self.pieces.clear();
        let keepout = Keepout::new(course);
        self.lagoon.build(course, theme, wardrobe, &keepout, &mut self.things);
        if theme.ground != Ground::Sea {
            self.land.build(course);
        }
        let (things, pieces, land) = (&mut self.things, &mut self.pieces, &mut self.land);
        places::furnish(&mut Plot { course, theme, keepout: &keepout, library, land, things, pieces });
    }

    // `player` is where the player's body is
    pub fn step(&mut self, player: Vec3, dt: f32) {
        self.clock += dt;
        self.lagoon.step(player, dt);
    }

    pub fn draw(&self, view: &View, wardrobe: &Wardrobe, queue: &mut Queue) {
        let models = self.models.of(self.theme.scene);
        let staged = view.eye.distance(STAGE) < 20.0;
        for thing in if staged { &self.stage } else { &self.things } {
            thing.draw(models, &self.theme, self.clock, view, queue);
        }
        if !staged {
            self.pieces.iter().for_each(|p| p.draw(self.clock, view, queue));
            self.lagoon.draw(view, wardrobe, &self.fan, queue);
        }
    }
}

#[cfg(test)]
mod tests;
