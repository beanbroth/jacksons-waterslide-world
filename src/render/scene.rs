use super::{View, shadow::ShadowMap};
use crate::core::Rgb;
use crate::world::{Ground, Theme};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3};
use std::f32::consts::TAU;

// Seconds after which the shaders' clock starts again. Everything they animate by it repeats in this time
const LOOP: f32 = 64.0;
// Pattern repeats a second that each layer of water on the slide runs down it, then turns a second of the clouds
const RUSH: [f64; 4] = [0.18, 0.38, 0.5, 0.0016];
// Pattern repeats a second that the sea's two layers drift, x and z of each
const SWELL: [f64; 4] = [0.0065, 0.004, -0.009, 0.013];
const AMBIENT: f32 = 0.6;
// How much of the sky's own colour ambient light keeps. More turns yellow plastic olive in the shade
const AMBIENT_HUE: f32 = 0.22;
// Toys stay bright and clean at night too
const DIMMEST: f32 = 0.7;
const GREY: Vec3 = Vec3::new(0.25, 0.6, 0.15);

#[derive(Clone, Copy, Default)]
pub struct Lagoon {
    pub center: Vec3,
    pub radius: f32,
}

// The rider cutting through the water
#[derive(Clone, Copy, Default)]
pub struct Wake {
    pub at: Vec3,
    pub up: Vec3,
    pub velocity: Vec3,
}

// Mirrored by the Scene block in shaders/scene.glsl
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Scene {
    view: [f32; 16],
    shadow: [f32; 16],
    eye: [f32; 4],
    right: [f32; 4],
    up: [f32; 4],
    ahead: [f32; 4],
    sun: [f32; 4],
    sun_color: [f32; 4],
    sky: [f32; 4],
    horizon: [f32; 4],
    ambient_up: [f32; 4],
    ambient_down: [f32; 4],
    sea: [f32; 4],
    shallows: [f32; 4],
    cloud: [f32; 4],
    lagoon: [f32; 4],
    rush: [f32; 4],
    swell: [f32; 4],
    wake: [f32; 4],
    wake_ahead: [f32; 4],
    wake_side: [f32; 4],
    map: [f32; 4],
    ground: [f32; 4],
    street: [f32; 4],
    walk: [f32; 4],
    lot: [f32; 4],
    green: [f32; 4],
}

impl Scene {
    pub fn new(view: &View, matrix: &Mat4, aspect: f32, theme: &Theme, shadow: Option<(&ShadowMap, &Mat4)>) -> Self {
        let ahead = (view.target - view.eye).normalize_or(Vec3::NEG_Z);
        let right = ahead.cross(view.up).normalize_or(Vec3::X);
        let up = right.cross(ahead);
        let tall = (view.fov * 0.5).tan();
        let scroll = |rates: [f64; 4]| rates.map(|r| (view.time as f64 * r).rem_euclid(1.0) as f32);
        let [sky, horizon, bounce] = [theme.sky, theme.horizon, theme.bounce].map(|c| Vec3::from(c.linear()));
        let ambient = |c: Vec3| (Vec3::splat(DIMMEST.max(c.dot(GREY))).lerp(c, AMBIENT_HUE) * AMBIENT).to_array();
        let color = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w];
        Self {
            view: matrix.to_cols_array(),
            shadow: shadow.map_or(Mat4::IDENTITY, |(_, m)| *m).to_cols_array(),
            eye: view.eye.extend(view.time.rem_euclid(LOOP) * TAU / LOOP).to_array(),
            right: (right * tall * aspect).extend(0.0).to_array(),
            up: (up * tall).extend(0.0).to_array(),
            ahead: ahead.extend(0.0).to_array(),
            sun: theme.sun_direction.extend(if shadow.is_some() { 1.0 } else { 0.0 }).to_array(),
            sun_color: color(theme.sun.linear(), theme.night),
            sky: color(theme.sky.linear(), theme.snow),
            horizon: color(theme.horizon.linear(), theme.haze),
            ambient_up: color(ambient(sky.lerp(horizon, 0.6) + Vec3::splat(0.12)), 0.0),
            ambient_down: color(ambient(bounce + Vec3::splat(0.12)), 0.0),
            sea: color(theme.sea.linear(), 0.0),
            shallows: color(theme.shallows.linear(), 0.0),
            cloud: color(theme.cloud.linear(), 0.0),
            lagoon: [0.0; 4],
            rush: scroll(RUSH),
            swell: scroll(SWELL),
            wake: [0.0; 4],
            wake_ahead: [0.0; 4],
            wake_side: [0.0; 4],
            map: shadow.map_or([0.0; 4], |(map, _)| [map.texel(), map.soft() as u32 as f32, 0.0, 0.0]),
            ground: [0.0; 4],
            street: [0.0; 4],
            walk: [0.0; 4],
            lot: [0.0; 4],
            green: [0.0; 4],
        }
    }

    // Without distance fog, for pictures of single things
    pub fn clear_air(mut self) -> Self {
        self.horizon[3] = 0.0;
        self
    }

    pub fn lagoon(mut self, lagoon: Lagoon) -> Self {
        self.lagoon = lagoon.center.extend(lagoon.radius).to_array();
        self
    }

    // `corner` and `size` are where the map of the land lies
    pub fn land(mut self, theme: &Theme, corner: Vec2, size: f32) -> Self {
        if let Ground::Land(land) = theme.ground {
            let color = |c: Rgb, w: f32| Vec3::from(c.linear()).extend(w).to_array();
            self.ground = [corner.x, corner.y, 1.0 / size.max(1.0), 1.0];
            self.street = color(land.street, land.lines);
            self.walk = color(land.walk, land.grid);
            self.lot = color(land.lot, land.roofs);
            self.green = color(land.green, 0.0);
        }
        self
    }

    pub fn wake(mut self, wake: Wake) -> Self {
        let speed = wake.velocity.length();
        let ahead = wake.velocity.normalize_or_zero();
        self.wake = wake.at.extend((speed / 12.0).min(1.0)).to_array();
        self.wake_ahead = ahead.extend(0.0).to_array();
        self.wake_side = ahead.cross(wake.up).normalize_or_zero().extend(0.0).to_array();
        self
    }
}
