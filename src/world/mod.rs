mod audience;
mod bustle;
mod footprint;
mod hills;
mod hole;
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
pub use stage::{STAGE, theme as home};
pub use theme::{Scene, Theme, WORLDS};

use crate::character::Wardrobe;
use crate::course::Course;
use crate::fx::Strike;
use crate::render::{HillMesh, Library, Meshes, Queue, View};
use bustle::Bustle;
use glam::Vec3;
use audience::WILDLY;
pub use hole::light;
use hole::Pitfall;
use keepout::Keepout;
use lagoon::Lagoon;
use models::{Fan, Models, Pit};
use piece::Piece;
use places::Plot;
use stage::Stage;
use thing::Thing;

// The scenery round the slide, the lagoon at its end and the little stage the title screen and wardrobe use
pub struct World {
    models: Models,
    theme: Theme,
    clock: f32,
    things: Vec<Thing>,
    pieces: Vec<Piece>,
    pub stage: Stage,
    lagoon: Lagoon,
    pit: Pitfall,
    pub land: LandMap,
    fan: Fan,
    pub hills: HillMesh,
    bustle: Bustle,
}

impl World {
    pub fn new(meshes: &mut Meshes, library: &Library) -> Self {
        Self {
            models: Models::new(meshes),
            theme: Theme::of(1),
            clock: 0.0,
            things: Vec::new(),
            pieces: Vec::new(),
            stage: Stage::new(library, meshes),
            lagoon: Lagoon::default(),
            pit: Pitfall::new(Pit::new(meshes)),
            land: LandMap::default(),
            fan: Fan::new(meshes),
            hills: HillMesh::default(),
            bustle: Bustle::default(),
        }
    }

    pub fn build(&mut self, course: &Course, theme: &Theme, wardrobe: &Wardrobe, library: &Library) {
        self.theme = *theme;
        self.things.clear();
        self.pieces.clear();
        let keepout = Keepout::new(course);
        self.lagoon.build(course, theme, wardrobe, library, &keepout, &mut self.things, &mut self.pieces);
        self.pit.build(course, theme, wardrobe);
        if theme.ground != Ground::Sea {
            self.land.build(course);
        }
        self.hills = HillMesh::default();
        self.bustle.clear();
        let (things, pieces, land, hills) = (&mut self.things, &mut self.pieces, &mut self.land, &mut self.hills);
        places::furnish(&mut Plot { course, theme, keepout: &keepout, library, land, things, pieces, hills, bustle: &mut self.bustle });
    }

    // `player` is where the player's body is
    pub fn step(&mut self, player: Vec3, strikes: &mut Vec<Strike>, dt: f32) {
        self.clock += dt;
        self.lagoon.audience.step(player, WILDLY, dt);
        self.pit.step(player, strikes, dt);
    }

    pub fn draw(&self, view: &View, wardrobe: &Wardrobe, queue: &mut Queue) {
        if queue.staged {
            return self.stage.draw(&self.models, self.clock, view, queue);
        }
        let models = self.models.of(self.theme.scene);
        self.things.iter().for_each(|t| t.draw(models, &self.theme, self.clock, view, queue));
        self.pieces.iter().for_each(|p| p.draw(self.clock, view, queue));
        self.bustle.draw(self.clock, view, queue);
        self.lagoon.draw(self.clock, view, queue);
        self.lagoon.audience.draw(view, wardrobe, &self.fan, queue);
        self.pit.draw(view, wardrobe, &self.fan, queue);
    }
}

#[cfg(test)]
mod tests;
