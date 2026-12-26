use crate::character::{Act, Cast, Drive, Outfit, Part, Puppet, STAND, Wardrobe, Wings, wardrobe::Wear};
use crate::core::{Spring, Tune};
use crate::course::{Course, Furniture, Hole, Spot, generate, mesh::{self, Skins}};
use crate::events::Event;
use crate::fx::{Fx, dizzy};
use crate::hud::Hud;
use crate::intro::{Intro, SHOW, Take};
use crate::props::{Smash, Stars, Trampoline};
use crate::render::{Library, Meshes, Queue, View};
use crate::sim::{bounce, round, CRUISE, Camera, Crowd, Input, Mode, RACERS, Rider, aim};
use crate::world::{STAGE, Theme, World, home, light};
use glam::{Affine3A, Vec3};
use std::iter::once;

const LONGEST_FRAME: f32 = 0.05;
pub const SUBSTEP: f32 = 1.0 / 90.0;
const COUNT_SECONDS: f32 = 2.4;
const FINISH_WAIT: f32 = 2.2;
// Long enough to groan, see stars and look at the restaurant
const GROAN_WAIT: f32 = 4.2;
// Seconds the autopilot lets the wings button be seen before it presses it
const BUTTON_SEEN: f32 = 1.2;
// Metres before and after the start of a loop or a trampoline where the wings are held back, and how full they show meanwhile
const FLIGHT: f32 = 320.0;
const LOOPED: f32 = 100.0;
const ALMOST: f32 = 0.95;
const TURN: Tune = Tune::new(1.4, 0.6);
// How hard the rider is pulled on to the line a scene of the intro asks for
const STRAIGHT: f32 = 0.05;
// The top of the head, in its own studs
const CROWN: Vec3 = Vec3::new(0.0, 0.8, 0.0);
// Where an arm hinges, in its own space
const SHOULDER: Vec3 = Vec3::new(0.0, 0.5, 0.0);

// The picture of Dash waving: how far into the wave, metres up to its middle, and radians it takes in
const STILL_FRAMES: usize = 60;
const STILL_MIDDLE: f32 = 1.0;
const STILL_FOV: f32 = 0.62;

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
    // Who the player is, if not someone of their own
    pub who: Option<Cast>,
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
    trampoline: Trampoline,
    pub world: World,
    library: Library,
    camera: Camera,
    bodies: Vec<(Vec3, Vec3)>,
    turning: Spring,
    act: Act,
    act_left: f32,
    intro: Intro,
    dash: Outfit,
    clock: f32,
    phase_clock: f32,
    counted: u32,
    place: u32,
    power: Power,
    wings: Wings,
}

// The level's wings, from the first star to the button
#[derive(Clone, Copy, PartialEq)]
enum Power {
    Earning,
    // Seconds the button has been up
    Ready(f32),
    Spent,
}

impl Game {
    pub fn new(meshes: &mut Meshes, library: Library) -> Self {
        let course = generate::generate(1);
        let player = Rider::new(&course, Spot { lane: 0, s: 4.0, x: 0.0 });
        Self {
            screen: Screen::Title,
            phase: Phase::Count,
            theme: Theme::of(1),
            hud: Hud::default(),
            fx: Fx::default(),
            outfit: Outfit::default(),
            who: None,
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
            furniture: Furniture::new(meshes, &library),
            smash: Smash::new(&library),
            trampoline: Trampoline::new(meshes, &library),
            world: World::new(meshes, &library),
            library,
            camera: Camera::default(),
            bodies: Vec::new(),
            turning: Spring::default(),
            act: Act::Idle,
            act_left: 0.0,
            intro: Intro::default(),
            dash: Outfit::of(Cast::Dash),
            clock: 0.0,
            phase_clock: 0.0,
            counted: 4,
            place: 1,
            power: Power::Earning,
            wings: Wings::new(meshes),
        }
    }

    // Builds the level's slide and puts everyone at the top. The caller hands the slide to the renderer
    pub fn start(&mut self, level: u32) -> Skins {
        self.course = generate::generate(level);
        self.theme = Theme::of(level);
        self.player = Rider::new(&self.course, Spot { lane: 0, s: 4.0, x: 0.0 });
        self.player.player = true;
        self.crowd.reset(&self.course, &self.wardrobe, self.who);
        self.stars.reset(&self.course);
        self.furniture.reset(&self.course);
        self.smash.reset(&self.course);
        self.trampoline.reset(&self.course);
        self.world.build(&self.course, &self.theme, &self.wardrobe, &self.library);
        self.fx.reset();
        self.fx.particles.floor = self.course.hole.as_ref().map_or(0.0, Hole::floor);
        self.camera.cut(&self.player);
        self.wings.fold();
        let drive = self.drive();
        self.puppet.place(&drive);
        self.screen = Screen::Race;
        self.phase = Phase::Count;
        self.phase_clock = 0.0;
        self.counted = 4;
        self.power = if self.course.wings.is_some() { Power::Earning } else { Power::Spent };
        self.hud.time = 0.0;
        self.steering = Input::default();
        mesh::build(&self.course)
    }

    pub fn intro(&mut self) -> Skins {
        let slide = self.start(SHOW);
        self.rest(Screen::Intro);
        self.intro = Intro::new(&self.course);
        slide
    }

    // Back to the stage, whatever was going on
    pub fn rest(&mut self, screen: Screen) {
        self.screen = screen;
        self.turn = 0.0;
        self.act_left = 0.0;
        self.wings.fold();
        self.fx.reset();
    }

    // The wings button was pressed
    pub fn soar(&mut self) {
        if matches!(self.power, Power::Ready(_)) && self.phase == Phase::Run && self.player.can_soar(&self.course) {
            self.power = Power::Spent;
            self.player.soar(&self.course, &mut self.fx);
        }
    }

    // Share of the stars the wings need. The last of it waits while a flight would take the rider into a loop or over
    // a trampoline
    fn earned(&self) -> f32 {
        let at = self.player.distance(&self.course);
        let loops = self.course.loops.iter().map(|l| self.course.lanes[l.lane].start + l.from);
        let mut sights = loops.chain(self.course.bounce.map(|b| self.course.lanes[b.lane + 1].start));
        let coming = self.power == Power::Earning && sights.any(|l| (l - FLIGHT..l + LOOPED).contains(&at));
        self.course.wings.map_or(0.0, |target| (self.stars.count as f32 / target as f32).min(if coming { ALMOST } else { 1.0 }))
    }

    fn earn(&mut self, dt: f32) {
        match self.power {
            Power::Ready(shown) => {
                self.power = Power::Ready(shown + dt);
                if self.autopilot && shown > BUTTON_SEEN {
                    self.soar();
                }
            }
            Power::Earning if self.earned() >= 1.0 => {
                self.power = Power::Ready(0.0);
                self.fx.say(Event::Wings, self.player.pos, 0.0, 0.0, 0.0);
            }
            _ => {}
        }
    }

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
        self.puppet.size = self.shown().size;
        let view = match self.screen {
            Screen::Race => {
                self.race(dt * round::pace(&self.course, &self.player) * bounce::pace(&self.player));
                self.camera.follow(&self.course, &self.player, aspect, self.clock, &self.fx.shake, real)
            }
            Screen::Intro => self.show(dt, real, aspect),
            Screen::Title | Screen::Wardrobe => self.stage(real, aspect),
        };
        (self.fx.looking, self.fx.aspect) = (view.target - view.eye, aspect);
        view
    }

    fn race(&mut self, dt: f32) {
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
        self.wings.step(self.player.mode == Mode::Soar, dt);
        let drive = self.drive();
        let knock = std::mem::take(&mut self.player.knock);
        if knock != Vec3::ZERO {
            self.puppet.hit(knock);
        }
        self.puppet.step(&drive, dt);
        self.crowd.pose(self.player.pos, dt);
        self.fill_hud();
    }

    fn show(&mut self, dt: f32, real: f32, aspect: f32) -> View {
        if let Some(spot) = self.intro.step(real) {
            self.cut(spot);
        }
        let view = if self.intro.staged() {
            self.wings.fold();
            self.stage(real, aspect)
        } else {
            self.race(dt);
            self.intro.film(&self.course, &self.player, aspect, self.clock, &self.fx.shake, real)
        };
        // The page is not told, or it would play and shout along
        self.fx.events.clear();
        view
    }

    // Everyone at full speed at a spot on the slide, with nothing taken or knocked over yet
    fn cut(&mut self, spot: Spot) {
        self.player = Rider::new(&self.course, spot);
        (self.player.player, self.player.speed) = (true, CRUISE);
        self.crowd.gather(&self.course, spot, self.intro.lead());
        self.stars.reset(&self.course);
        self.smash.reset(&self.course);
        self.trampoline.reset(&self.course);
        self.fx.reset();
        self.phase = Phase::Run;
        self.wings.fold();
        if self.intro.take == Take::Wings {
            self.player.soar(&self.course, &mut self.fx);
        }
        let drive = self.drive();
        self.puppet.place(&drive);
        self.intro.cut(&self.player);
    }

    fn run(&mut self, dt: f32) {
        let steps = (dt / SUBSTEP).ceil().max(1.0);
        let input = Input { axis: self.steering.axis, drag: self.steering.drag * self.camera.span / steps };
        self.steering.drag = 0.0;
        for _ in 0..steps as usize {
            let dt = dt / steps;
            let input = match (self.screen, self.intro.hold()) {
                (Screen::Intro, Some(x)) => Input { axis: 0.0, drag: (x - self.player.spot.x) * STRAIGHT },
                (Screen::Intro, None) => self.crowd.autopilot(&self.course, &self.player, dt),
                _ if self.autopilot => self.crowd.autopilot(&self.course, &self.player, dt),
                _ => input,
            };
            self.player.step(&self.course, input, dt, &mut self.fx);
            self.crowd.step(&self.course, &mut self.player, dt, &mut self.fx);
        }
        if self.stars.step(self.player.pos, self.player.mode == Mode::Soar, dt, &mut self.fx) {
            self.player.spur();
            self.fx.say(Event::Row, self.player.pos, 0.0, 0.0, 0.0);
            self.fx.halo(&self.player);
        }
        self.earn(dt);
        self.bodies.clear();
        self.bodies.push((self.player.pos, self.player.vel));
        self.crowd.bodies(&mut self.bodies);
        self.player.speed *= self.smash.step(&self.course, &self.bodies, dt, &mut self.fx);
        let riders = once(&self.player).chain(self.crowd.riders().map(|(r, _)| r));
        self.trampoline.step(&self.course, riders, &mut self.smash, dt, &mut self.fx);
        self.fx.trail(&self.course, &self.player, self.outfit.items[Wear::Trail as usize], dt);
        self.fx.wakes(&self.course, once((&self.player, true)).chain(self.crowd.riders()), dt);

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
        let hello = self.screen == Screen::Intro;
        let act = if hello { self.intro.act() } else { self.act };
        self.puppet.step(&Drive { act, root, velocity: Vec3::ZERO, steer: 0.0, ground: STAGE, up: Vec3::Y }, dt);
        self.fill_hud();

        let (eye, target, fov) = self.world.stage.frame(aspect, hello, self.clock);
        let view = aim(eye, target, fov, STAGE, self.clock, &self.fx.shake);
        if hello {
            let head = view.matrix(aspect).project_point3(self.puppet.parts()[Part::Head as usize].transform_point3(CROWN));
            self.hud.head = [head.x * 0.5 + 0.5, 0.5 - head.y * 0.5];
        }
        view
    }

    // Whatever is on the back makes way for the wings
    fn shown(&self) -> Outfit {
        let mut outfit = if self.screen == Screen::Intro { self.dash } else { self.outfit };
        if self.wings.out() {
            outfit.items[Wear::Back as usize] = 0;
        }
        outfit
    }

    fn drive(&self) -> Drive {
        let p = &self.player;
        let act = match p.mode {
            Mode::Slide => Act::Belly,
            Mode::Fly => Act::Fly,
            Mode::Mat => Act::Flop,
            Mode::Rim => Act::Trick,
            Mode::Soar => Act::Soar,
            Mode::Pool => Act::Float,
            Mode::Fall | Mode::Floor => p.fall.act(),
        };
        let root = Affine3A::from_translation(Vec3::Y * self.wings.lift()) * p.root();
        Drive { act, root, velocity: p.vel, steer: p.steer, ground: p.ground, up: p.up }
    }

    fn fill_hud(&mut self) {
        let earned = if self.power == Power::Spent || !self.player.can_soar(&self.course) { 0.0 } else { self.earned() };
        let h = &mut self.hud;
        h.phase = self.phase as u32 as f32;
        h.progress = self.player.progress(&self.course).clamp(0.0, 1.0);
        h.speed = self.player.vel.length();
        h.stars = self.stars.count as f32;
        h.place = self.crowd.place() as f32;
        h.racers = RACERS as f32;
        h.airborne = matches!(self.player.mode, Mode::Fly | Mode::Rim | Mode::Fall | Mode::Mat) as u32 as f32;
        h.steer = self.player.steer;
        h.length = self.course.length;
        h.wings = earned;
        h.soar = self.player.soar;
        h.wet = self.player.wet;
        h.take = self.intro.take as u32 as f32;
    }

    // Queues Dash mid wave for the page's own picture, without the waving arm or nothing but it. `hud.head` is then the top of
    // the head or the shoulder in the picture. See tools/still.mjs
    pub fn still(&mut self, arm: bool, queue: &mut Queue) -> View {
        let root = Affine3A::from_translation(STAGE + Vec3::Y * STAND);
        let drive = Drive { act: Act::Hail, root, velocity: Vec3::ZERO, steer: 0.0, ground: STAGE, up: Vec3::Y };
        let mut puppet = Puppet::new(0);
        puppet.place(&drive);
        for _ in 0..STILL_FRAMES {
            puppet.step(&drive, 1.0 / 60.0);
        }
        let mut parts = *puppet.parts();
        let (eye, _, _) = self.world.stage.frame(1.6, true, 0.0);
        let target = STAGE + Vec3::Y * STILL_MIDDLE;
        let view = View { eye, target, up: Vec3::Y, fov: STILL_FOV, focus: STAGE, time: 0.0 };
        let mark = if arm { parts[Part::LeftArm as usize].transform_point3(SHOULDER) } else { parts[Part::Head as usize].transform_point3(CROWN) };
        let mark = view.matrix(1.0).project_point3(mark);
        self.hud.head = [mark.x * 0.5 + 0.5, 0.5 - mark.y * 0.5];
        for (i, part) in parts.iter_mut().enumerate() {
            if (i == Part::LeftArm as usize) != arm {
                part.translation.y -= 100.0;
            }
        }
        self.wardrobe.draw(&self.dash, &parts, queue);
        view
    }

    // The menus have their own light, whatever level is next, and so has the bottom of a hole
    pub fn light(&self, view: &View) -> Theme {
        match &self.course.hole {
            _ if self.staged() => home(),
            Some(hole) => light(&self.theme, hole, view.eye),
            None => self.theme,
        }
    }

    fn staged(&self) -> bool {
        match self.screen {
            Screen::Title | Screen::Wardrobe => true,
            Screen::Race => false,
            Screen::Intro => self.intro.staged(),
        }
    }

    pub fn draw(&self, view: &View, queue: &mut Queue) {
        queue.staged = self.staged();
        self.world.draw(view, &self.wardrobe, queue);
        self.wardrobe.draw(&self.shown(), self.puppet.parts(), queue);
        self.wings.draw(self.puppet.parts(), queue);
        self.fx.draw(view, queue);
        if !queue.staged {
            self.fx.draw_wakes(&self.course, queue);
            if self.player.mode == Mode::Floor {
                dizzy(self.puppet.parts(), self.clock, self.player.fall.daze(), queue);
            }
            self.crowd.draw(&self.wardrobe, view, queue);
            self.stars.draw(view.eye, queue);
            self.furniture.draw(view.eye, queue);
            self.smash.draw(view.eye, queue);
            self.trampoline.draw(view.eye, queue);
        }
    }
}
