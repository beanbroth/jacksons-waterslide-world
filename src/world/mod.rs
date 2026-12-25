mod audience;
mod hole;
mod keepout;
mod lagoon;
mod hills;
mod models;
mod piece;
mod places;
mod scenery;
mod stage;
mod theme;
mod thing;

pub use theme::{Scene, Theme, WORLDS};

use crate::character::Wardrobe;
use crate::course::Course;
use crate::fx::Strike;
use crate::render::{HillMesh, Library, Meshes, Queue, View};
use glam::Vec3;
use audience::WILDLY;
pub use hole::light;
use hole::Pitfall;
use keepout::Keepout;
use lagoon::Lagoon;
use models::{Fan, Models, Pit};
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
    pit: Pitfall,
    fan: Fan,
    pub hills: HillMesh,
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
            pit: Pitfall::new(Pit::new(meshes)),
            fan: Fan::new(meshes),
            hills: HillMesh::default(),
        }
    }

    pub fn build(&mut self, course: &Course, theme: &Theme, wardrobe: &Wardrobe, library: &Library) {
        self.theme = *theme;
        stage::build(theme, &mut self.stage);
        self.things.clear();
        self.pieces.clear();
        let keepout = Keepout::new(course);
        self.lagoon.build(course, theme, wardrobe, &keepout, &mut self.things);
        self.pit.build(course, theme, wardrobe);
        self.hills = HillMesh::default();
        let (things, pieces, hills) = (&mut self.things, &mut self.pieces, &mut self.hills);
        places::furnish(&mut Plot { course, theme, keepout: &keepout, library, things, pieces, hills });
    }

    // `player` is where the player's body is
    pub fn step(&mut self, player: Vec3, strikes: &mut Vec<Strike>, dt: f32) {
        self.clock += dt;
        self.lagoon.audience.step(player, WILDLY, dt);
        self.pit.step(player, strikes, dt);
    }

    pub fn draw(&self, view: &View, wardrobe: &Wardrobe, queue: &mut Queue) {
        let models = self.models.of(self.theme.scene);
        let staged = view.eye.distance(STAGE) < 20.0;
        for thing in if staged { &self.stage } else { &self.things } {
            thing.draw(models, &self.theme, self.clock, view, queue);
        }
        if !staged {
            self.pieces.iter().for_each(|p| p.draw(self.clock, view, queue));
            self.lagoon.audience.draw(view, wardrobe, &self.fan, queue);
            self.pit.draw(view, wardrobe, &self.fan, queue);
        }
    }
}

#[cfg(test)]
mod tests;
