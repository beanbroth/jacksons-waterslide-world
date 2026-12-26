pub mod character;
pub mod core;
pub mod course;
pub mod events;
pub mod fx;
pub mod game;
pub mod hud;
pub mod intro;
pub mod props;
pub mod render;
pub mod sim;
mod still;
pub mod world;

use crate::character::{Act, Cast, Outfit};
use crate::core::Rgb;
use crate::course::mesh::Skins;
use crate::events::{EVENT_FLOATS, Event};
use crate::game::{Game, Screen};
use crate::render::{Library, Meshes, Queue, Renderer};
use glam::Vec3;
use wasm_bindgen::prelude::*;

// Metres across the pool at the slide's end, from its middle
const LAGOON: f32 = 22.0;
// And of what is cut out of the ground there instead, well under the rock round the hole
const HOLE: f32 = 18.0;

#[wasm_bindgen]
pub struct App {
    game: Game,
    renderer: Renderer,
    queue: Queue,
}

#[wasm_bindgen]
impl App {
    #[wasm_bindgen(constructor)]
    // `models` is every file of web/models, end to end
    pub fn new(canvas: web_sys::HtmlCanvasElement, models: &[u8]) -> Result<App, JsValue> {
        std::panic::set_hook(Box::new(|info| web_sys::console::error_1(&info.to_string().into())));
        let mut meshes = Meshes::default();
        let library = Library::read(models, &mut meshes);
        let game = Game::new(&mut meshes, library);
        let queue = Queue::new(meshes.0.len());
        let renderer = Renderer::new(&canvas, meshes)?;
        Ok(App { game, renderer, queue })
    }

    // In real pixels
    pub fn resize(&mut self, width: u32, height: u32) {
        self.renderer.resize(width, height);
    }

    pub fn frame(&mut self, dt: f32) {
        self.game.fx.events.clear();
        let aspect = self.renderer.aspect();
        let view = self.game.step(dt, aspect);
        self.queue.clear();
        self.game.draw(&view, &mut self.queue);
        self.renderer.draw(&view, &self.game.light(&view), &self.queue);

        let matrix = view.matrix(aspect);
        let events = &mut self.game.fx.events;
        for (at, event) in events.places.iter().zip(events.floats.chunks_mut(EVENT_FLOATS)) {
            let clip = matrix * at.extend(1.0);
            if clip.w > 0.0 {
                event[4] = clip.x / clip.w * 0.5 + 0.5;
                event[5] = 0.5 - clip.y / clip.w * 0.5;
            }
        }
    }

    pub fn start(&mut self, level: u32) {
        let slide = self.game.start(level);
        self.build(&slide);
    }

    fn build(&mut self, slide: &Skins) {
        self.renderer.set_slide(slide);
        self.renderer.set_hills(&self.game.world.hills);
        let course = &self.game.course;
        let (lagoon, hole) = if course.hole.is_some() { (0.0, HOLE) } else { (LAGOON, 0.0) };
        self.renderer.set_lagoon(course.pool, lagoon);
        self.renderer.set_hole(course.pool, hole);
        self.renderer.set_land(&self.game.world.land);
    }

    // Called by web/js/quality.js. `shadow` is texels across the shadow map, 0 for none
    pub fn quality(&mut self, shadow: u32, particles: usize) {
        self.renderer.set_shadow(shadow);
        self.game.fx.particles.limit = particles;
    }

    // Dash says hello and shows the game off until another screen opens. `Hud::take` is the scene that is on
    pub fn intro(&mut self) {
        let slide = self.game.intro();
        self.build(&slide);
    }

    // The page has its own Dash waving since before the game was there, and is `at` seconds into a wave
    pub fn greet(&mut self, at: f32) {
        self.game.greet(at);
    }

    // The wings button
    pub fn soar(&mut self) {
        self.game.soar();
    }

    pub fn title(&mut self) {
        self.game.rest(Screen::Title);
    }

    pub fn wardrobe(&mut self) {
        self.game.rest(Screen::Wardrobe);
    }

    pub fn pause(&mut self, paused: bool) {
        self.game.paused = paused;
    }

    pub fn shake(&mut self, on: bool) {
        self.game.fx.shake.off = !on;
    }

    pub fn steer(&mut self, axis: f32) {
        self.game.steering.axis = axis.clamp(-1.0, 1.0);
    }

    pub fn drag(&mut self, across: f32) {
        self.game.steering.drag += across;
    }

    // An AI hand steers the player, for tests and demos
    pub fn autopilot(&mut self, on: bool) {
        self.game.autopilot = on;
    }

    // Turns the stage's character, in radians
    pub fn turn(&mut self, by: f32) {
        self.game.turn += by;
    }

    // The character on the stage was tapped
    pub fn poke(&mut self) {
        let acts = [Act::Wave, Act::Cheer, Act::Dance];
        let act = acts[self.game.fx.rng.below(acts.len())];
        self.game.act(act, 2.0);
        self.game.fx.say(Event::Poke, world::STAGE + Vec3::Y, 0.0, 0.0, 0.0);
    }

    pub fn admire(&mut self) {
        self.game.act(Act::Admire, 1.4);
    }

    pub fn wear(&mut self, slot: usize, item: u8) {
        if let Some(worn) = self.game.outfit.items.get_mut(slot) {
            *worn = item;
        }
    }

    // `which` is 0 or 1, a colour is 0xrrggbb
    pub fn paint(&mut self, slot: usize, which: usize, color: u32) {
        if let Some(c) = self.game.outfit.colors.get_mut(slot).and_then(|c| c.get_mut(which)) {
            *c = Rgb::hex(color);
        }
    }

    pub fn skin(&mut self, color: u32) {
        self.game.outfit.skin = Rgb::hex(color);
    }

    pub fn catalog(&self) -> String {
        self.game.wardrobe.catalog()
    }

    // The ready-made people
    pub fn cast(&self) -> String {
        self.game.wardrobe.cast()
    }

    // One of the `cast` by place, or someone of the player's own past its end. What they wear is set apart
    pub fn be(&mut self, who: usize) {
        self.game.who = Cast::PICK.get(who).copied();
        self.game.outfit.size = Cast::size(self.game.who);
    }

    pub fn cheer(&mut self) {
        self.game.act(Act::Cheer, 2.2);
    }

    // As `thumbnail`, of someone whole. `colors` has two a slot
    pub fn portrait(&mut self, who: usize, worn: &[u8], colors: &[u32], skin: u32, size: u32) -> Vec<u8> {
        let mut outfit = Outfit { skin: Rgb::hex(skin), size: Cast::size(Cast::PICK.get(who).copied()), ..Outfit::default() };
        outfit.items.iter_mut().zip(worn).for_each(|(slot, item)| *slot = *item);
        outfit.colors.iter_mut().flatten().zip(colors).for_each(|(slot, color)| *slot = Rgb::hex(*color));
        self.queue.clear();
        let view = self.game.wardrobe.portrait(&outfit, &mut self.queue);
        self.renderer.thumbnail(&view, &crate::world::Theme::of(1), &self.queue, size)
    }

    // RGBA rows for an ImageData, `size` pixels square
    pub fn thumbnail(&mut self, slot: usize, item: u8, a: u32, b: u32, size: u32) -> Vec<u8> {
        self.queue.clear();
        let view = self.game.wardrobe.icon(slot, item, Rgb::hex(a), Rgb::hex(b), &mut self.queue);
        self.renderer.thumbnail(&view, &crate::world::Theme::of(1), &self.queue, size)
    }

    // As `thumbnail`, of one layer of Dash. Only for tools/still.mjs
    pub fn still(&mut self, layer: usize, size: u32) -> Vec<u8> {
        self.queue.clear();
        let view = still::layer(layer, &self.game.wardrobe, &self.game.dash, &mut self.queue);
        self.renderer.thumbnail(&view, &crate::world::home(), &self.queue, size)
    }

    // Draws the stage with nobody on it. Only for tools/worlds.mjs
    pub fn backdrop(&mut self) {
        let view = self.game.step(0.0, self.renderer.aspect());
        self.queue.clear();
        self.queue.staged = true;
        self.game.world.draw(&view, &self.game.wardrobe, &mut self.queue);
        self.renderer.draw(&view, &self.game.light(&view), &self.queue);
    }

    // How those layers move. Only for tools/still.mjs
    pub fn moves(&self) -> Vec<f32> {
        still::moves(&self.game.wardrobe, &self.game.dash)
    }

    pub fn theme(&self) -> String {
        self.game.theme.name.into()
    }

    pub fn hud(&self) -> *const f32 {
        (&raw const self.game.hud).cast()
    }

    pub fn events(&self) -> *const f32 {
        self.game.fx.events.floats.as_ptr()
    }

    pub fn event_floats(&self) -> usize {
        self.game.fx.events.floats.len()
    }
}
