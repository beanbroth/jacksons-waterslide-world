use crate::character::{Act, Drive, Outfit, Puppet, STAND, Wardrobe, wardrobe::Wear};
use crate::core::{Spring, Tune, wave};
use crate::course::{Course, Furniture, Hole, Spot, generate, mesh};
use crate::events::Event;
use crate::fx::{Fx, dizzy};
use crate::hud::Hud;
use crate::props::{Smash, Stars};
use crate::render::{Library, Meshes, Queue, SlideChunk, View, Wake};
use crate::sim::{Camera, Crowd, Input, Mode, RACERS, Rider, aim};
use crate::world::{STAGE, Theme, World, light};
use glam::{Affine3A, Vec3};

const LONGEST_FRAME: f32 = 0.05;
pub const SUBSTEP: f32 = 1.0 / 90.0;
const COUNT_SECONDS: f32 = 2.4;
const FINISH_WAIT: f32 = 2.2;
// Long enough to groan, see stars and look at the restaurant
const GROAN_WAIT: f32 = 4.2;
const TURN: Tune = Tune::new(1.4, 0.6);

// Mirrored by SCREEN in web/js/bridge.js
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    Wardrobe,
    Race,
    Intro,
}

// Mirrored by PHASE in web/js/bridge.js
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Count,
    Run,
    Pool,
    Done,
    // Down the hole, then in the heap at the bottom
    Fall,
    Ground,
}

pub struct Game {
    pub screen: Screen,
    pub phase: Phase,
    pub theme: Theme,
    pub hud: Hud,
    pub fx: Fx,
    pub outfit: Outfit,
    pub wardrobe: Wardrobe,
    pub steering: Input,
    pub paused: bool,
    pub autopilot: bool,
    // Radians the wardrobe's character is turned by a finger
    pub turn: f32,
    pub course: Course,
    player: Rider,
    puppet: Puppet,
    crowd: Crowd,
    stars: Stars,
    furniture: Furniture,
    smash: Smash,
    pub world: World,
    library: Library,
    camera: Camera,
    bodies: Vec<(Vec3, Vec3)>,
    turning: Spring,
    act: Act,
    act_left: f32,
    clock: f32,
    phase_clock: f32,
    counted: u32,
    place: u32,
}

impl Game {
    pub fn new(meshes: &mut Meshes, library: Library) -> Self {
        let course = generate::generate(1);
        let player = Rider::new(&course, Spot { lane: 0, s: 4.0, x: 0.0 });
        let mut game = Self {
            screen: Screen::Title,
            phase: Phase::Count,
            theme: Theme::of(1),
            hud: Hud::default(),
            fx: Fx::default(),
            outfit: Outfit::default(),
            wardrobe: Wardrobe::new(meshes),
            steering: Input::default(),
            paused: false,
            autopilot: false,
            turn: 0.0,
            course,
            player,
            puppet: Puppet::new(0),
            crowd: Crowd::new(meshes),
            stars: Stars::new(meshes),
            furniture: Furniture::new(meshes),
            smash: Smash::new(meshes),
            world: World::new(meshes),
            library,
            camera: Camera::default(),
            bodies: Vec::new(),
            turning: Spring::default(),
            act: Act::Idle,
            act_left: 0.0,
            clock: 0.0,
            phase_clock: 0.0,
            counted: 4,
            place: 1,
        };
        game.start(1);
        game.screen = Screen::Title;
        game
    }

    // Builds the level's slide and puts everyone at the top. The caller hands the slide to the renderer
    pub fn start(&mut self, level: u32) -> Vec<SlideChunk> {
        self.course = generate::generate(level);
        self.theme = Theme::of(level);
        self.player = Rider::new(&self.course, Spot { lane: 0, s: 4.0, x: 0.0 });
        self.player.player = true;
        self.crowd.reset(&self.course, &self.wardrobe);
        self.stars.reset(&self.course);
        self.furniture.reset(&self.course);
        self.smash.reset(&self.course);
        self.world.build(&self.course, &self.theme, &self.wardrobe, &self.library);
        self.fx.reset();
        self.fx.particles.floor = self.course.hole.as_ref().map_or(0.0, Hole::floor);
        self.camera.cut(&self.player);
        let drive = self.drive();
        self.puppet.place(&drive);
        self.screen = Screen::Race;
        self.phase = Phase::Count;
        self.phase_clock = 0.0;
        self.counted = 4;
        self.hud.time = 0.0;
        self.steering = Input::default();
        mesh::build(&self.course)
    }

    // The wings button was pressed
    pub fn soar(&mut self) {}

    // Plays an act on the title or wardrobe stage, then goes back to idling
    pub fn act(&mut self, act: Act, seconds: f32) {
        self.act = act;
        self.act_left = seconds;
    }

    pub fn step(&mut self, real: f32, aspect: f32) -> View {
        let real = if self.paused { 0.0 } else { real.clamp(0.0, LONGEST_FRAME) };
        self.clock += real;
        let dt = self.fx.step(real);
        self.world.step(self.player.pos, &mut self.fx.strikes, dt);
        let view = if self.screen == Screen::Race { self.race(dt, real, aspect) } else { self.stage(real, aspect) };
        self.fx.looking = view.target - view.eye;
        view
    }

    fn race(&mut self, dt: f32, real: f32, aspect: f32) -> View {
        self.phase_clock += dt;
        self.furniture.step(dt);
        if self.phase == Phase::Count {
            let left = (COUNT_SECONDS - self.phase_clock) / COUNT_SECONDS * 3.0;
            if left <= 0.0 {
                self.phase = Phase::Run;
                self.fx.say(Event::Go, self.player.pos, 0.0, 0.0, 0.0);
            } else if (left.ceil() as u32) < self.counted {
                self.counted = left.ceil() as u32;
                self.fx.say(Event::Count, self.player.pos, self.counted as f32, 0.0, 0.0);
            }
        } else {
            self.run(dt);
        }
        let drive = self.drive();
        let knock = std::mem::take(&mut self.player.knock);
        if knock != Vec3::ZERO {
            self.puppet.hit(knock);
        }
        self.puppet.step(&drive, dt);
        self.crowd.pose(self.player.pos, dt);
        self.fill_hud();
        self.camera.follow(&self.course, &self.player, aspect, self.clock, &self.fx.shake, real)
    }

    fn run(&mut self, dt: f32) {
        let steps = (dt / SUBSTEP).ceil().max(1.0);
        let input = Input { axis: self.steering.axis, drag: self.steering.drag * self.camera.span / steps };
        self.steering.drag = 0.0;
        for _ in 0..steps as usize {
            let dt = dt / steps;
            let input = if self.autopilot { self.crowd.autopilot(&self.course, &self.player, dt) } else { input };
            self.player.step(&self.course, input, dt, &mut self.fx);
            self.crowd.step(&self.course, &mut self.player, dt, &mut self.fx);
        }
        self.stars.step(self.player.pos, dt, &mut self.fx);
        self.bodies.clear();
        self.bodies.push((self.player.pos, self.player.vel));
        self.crowd.bodies(&mut self.bodies);
        self.player.speed *= self.smash.step(&self.course, &self.bodies, dt, &mut self.fx);
        self.fx.trail(&self.course, &self.player, self.outfit.items[Wear::Trail as usize], dt);

        if self.phase == Phase::Run {
            self.hud.time += dt;
            if self.crowd.place() != self.place {
                self.place = self.crowd.place();
                self.fx.say(Event::Place, self.player.pos, self.place as f32, 0.0, 0.0);
            }
        }
        let next = match (self.phase, self.player.mode) {
            (Phase::Run, Mode::Pool) => Phase::Pool,
            (Phase::Run, Mode::Fall) => Phase::Fall,
            (Phase::Fall, Mode::Floor) => Phase::Ground,
            (phase, _) => phase,
        };
        if next != self.phase {
            self.phase = next;
            self.phase_clock = 0.0;
        }
        let wait = if self.phase == Phase::Pool { FINISH_WAIT } else { GROAN_WAIT };
        if matches!(self.phase, Phase::Pool | Phase::Ground) && self.phase_clock > wait {
            self.phase = Phase::Done;
            self.fx.say(Event::Finish, self.player.pos, self.place as f32, self.stars.count as f32, 0.0);
        }
    }

    fn stage(&mut self, dt: f32, aspect: f32) -> View {
        self.act_left -= dt;
        if self.act_left <= 0.0 {
            self.act = Act::Idle;
        }
        if self.screen == Screen::Wardrobe {
            self.fx.show_off(self.outfit.items[Wear::Trail as usize], STAGE, dt);
        }
        let turn = self.turning.step(self.turn, TURN, dt);
        let root = Affine3A::from_rotation_y(turn);
        let root = Affine3A::from_translation(STAGE + Vec3::Y * STAND) * root;
        let act = self.act;
        self.puppet.step(&Drive { act, root, velocity: Vec3::ZERO, steer: 0.0, ground: STAGE, up: Vec3::Y }, dt);
        self.fill_hud();

        // The menu's column takes the left of a wide screen and the bottom of a tall one
        let middle = STAGE + Vec3::Y * 1.0;
        let (side, drop, back, lift) = if aspect > 1.0 { (-1.1, 0.0, 4.4, 0.7) } else { (0.0, -0.9, 6.8, 1.4) };
        let drift = Vec3::new(0.12 * wave(self.clock * 0.05), 0.06 * wave(self.clock * 0.08), 0.0);
        let target = middle + Vec3::new(side, drop, 0.0);
        aim(target + Vec3::new(0.0, lift, back) + drift, target, 0.75, STAGE, self.clock, &self.fx.shake)
    }

    fn drive(&self) -> Drive {
        let p = &self.player;
        let act = match p.mode {
            Mode::Slide => Act::Belly,
            Mode::Fly => Act::Fly,
            Mode::Rim => Act::Trick,
            Mode::Pool => Act::Float,
            Mode::Fall | Mode::Floor => p.fall.act(),
        };
        Drive { act, root: p.root(), velocity: p.vel, steer: p.steer, ground: p.ground, up: p.up }
    }

    fn fill_hud(&mut self) {
        let h = &mut self.hud;
        h.phase = self.phase as u32 as f32;
        h.progress = self.player.progress(&self.course).clamp(0.0, 1.0);
        h.speed = self.player.vel.length();
        h.stars = self.stars.count as f32;
        h.place = self.crowd.place() as f32;
        h.racers = RACERS as f32;
        h.airborne = matches!(self.player.mode, Mode::Fly | Mode::Rim | Mode::Fall) as u32 as f32;
        h.steer = self.player.steer;
        h.length = self.course.length;
        h.wings = 0.0;
        h.soar = self.player.soar;
        h.wet = self.player.wet;
    }

    // The level's light, or the cave's as the view goes down the hole
    pub fn light(&self, view: &View) -> Theme {
        match &self.course.hole {
            Some(hole) if self.screen == Screen::Race => light(&self.theme, hole, view.eye),
            _ => self.theme,
        }
    }

    pub fn draw(&self, view: &View, queue: &mut Queue) {
        self.world.draw(view, &self.wardrobe, queue);
        self.wardrobe.draw(&self.outfit, self.puppet.parts(), queue);
        self.fx.draw(view, queue);
        if self.screen == Screen::Race {
            if self.player.mode == Mode::Slide {
                queue.wake = Wake { at: self.player.pos, up: self.player.up, velocity: self.player.vel };
            }
            if self.player.mode == Mode::Floor {
                dizzy(self.puppet.parts(), self.clock, self.player.fall.daze(), queue);
            }
            self.crowd.draw(&self.wardrobe, view.eye, queue);
            self.stars.draw(view.eye, queue);
            self.furniture.draw(view.eye, queue);
            self.smash.draw(view.eye, queue);
        }
    }
}
