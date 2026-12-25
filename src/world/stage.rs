use super::models::{Kind, stage::POT};
use super::scenery::dress;
use super::thing::Thing;
use super::{STAGE, Scene, Theme};
use crate::core::{Rgb, Rng, color::STAR_GOLD, color::WHITE};
use glam::Vec3;

// Kind, place round the stage, yaw and scale. The camera looks down -z with the character right of the middle on a wide
// screen, and sees a tenth as far to each side as ahead on a tall one
const SKY: [(Kind, [f32; 3], f32, f32); 16] = [
    (Kind::Islet, [-19.0, 3.0, -40.0], 0.6, 1.0),
    (Kind::Islet, [17.0, 6.5, -44.0], 2.4, 1.1),
    (Kind::Balloon, [-7.0, 14.0, -66.0], 0.0, 1.2),
    (Kind::Balloon, [27.0, 13.0, -62.0], 1.0, 1.3),
    (Kind::Balloon, [40.0, 19.0, -80.0], 2.0, 1.6),
    (Kind::Balloon, [-46.0, 23.0, -96.0], 0.5, 1.9),
    (Kind::Cloud, [-24.0, -5.0, -44.0], 0.2, 1.7),
    (Kind::Cloud, [30.0, -4.0, -50.0], 0.4, 1.9),
    (Kind::Cloud, [9.0, -9.0, -78.0], 0.0, 2.6),
    (Kind::Cloud, [-52.0, 9.0, -110.0], -0.2, 3.0),
    (Kind::Cloud, [62.0, 30.0, -140.0], 0.1, 3.6),
    (Kind::Cloud, [-14.0, 30.0, -150.0], 0.3, 2.8),
    (Kind::BirdBody, [9.0, 5.0, -29.0], 0.0, 0.8),
    (Kind::BirdBody, [-17.0, 7.0, -38.0], 2.0, 0.9),
    (Kind::Blimp, [-70.0, 34.0, -170.0], 1.1, 3.0),
    (Kind::Bunting, [-13.0, 2.5, -25.0], 1.2, 0.9),
];
const SEA: [(Kind, [f32; 2], f32, f32); 12] = [
    (Kind::WheelStand, [62.0, -122.0], -0.35, 1.45),
    (Kind::Corkscrew, [-78.0, -128.0], 0.4, 1.35),
    (Kind::HillIsle, [-34.0, -262.0], 0.6, 1.9),
    (Kind::BeaconIsle, [118.0, -235.0], 0.3, 1.7),
    (Kind::BeachIsle, [62.0, -330.0], 2.6, 2.3),
    (Kind::BeachIsle, [-190.0, -300.0], 1.0, 2.3),
    (Kind::Swoop, [-140.0, -200.0], 0.9, 1.5),
    (Kind::Skelter, [18.0, -215.0], 0.3, 1.7),
    (Kind::Duck, [-78.0, -215.0], 0.7, 5.5),
    (Kind::Flamingo, [62.0, -225.0], -0.6, 5.5),
    (Kind::Boat, [-8.0, -330.0], 1.2, 3.2),
    (Kind::Boat, [160.0, -290.0], -1.0, 3.0),
];
const STARS: [[f32; 3]; 2] = [[0.95, 2.4, -1.3], [2.6, 1.3, -0.5]];

// The little deck the character stands on for the title screen and the wardrobe, and what lies behind it
pub fn build(theme: &Theme, things: &mut Vec<Thing>) {
    let mut rng = Rng::new(12);
    things.clear();
    let mut put = |kind: Kind, at: Vec3, yaw: f32, scale: f32, tint: Option<(Rgb, Rgb)>| {
        let (a, b) = dress(kind, theme, &mut rng);
        let (a, b) = tint.unwrap_or((a, b));
        things.push(Thing::new(kind, STAGE + at, yaw, scale).tint(a, b));
    };
    let sea = Vec3::NEG_Y * STAGE.y;
    put(Kind::Deck, Vec3::ZERO, 0.0, 1.0, None);
    put(Kind::DeckSlide, Vec3::ZERO, 0.0, 1.0, None);
    put(Kind::Tree, POT + Vec3::Y * 0.5, 0.8, if theme.scene == Scene::Winter { 0.26 } else { 0.34 }, None);
    put(Kind::Duck, Vec3::new(-1.4, 0.13, 0.25), 0.5, 0.17, Some((Rgb::hex(0xffcc26), WHITE)));
    put(Kind::BeachBall, Vec3::new(1.45, 0.07, -0.2), 0.3, 0.15, None);
    for at in STARS {
        put(Kind::Star, at.into(), at[0], 0.26, Some((STAR_GOLD, WHITE)));
    }
    for (kind, at, yaw, scale) in SKY {
        let kind = match (kind, theme.scene) {
            (Kind::BirdBody, Scene::Night) | (Kind::Bunting, Scene::Night) => Kind::Lantern,
            (Kind::BirdBody, Scene::Winter) => Kind::Parcel,
            _ => kind,
        };
        put(kind, at.into(), yaw, scale, None);
    }
    for (kind, [x, z], yaw, scale) in SEA {
        put(kind, sea + Vec3::new(x, 0.0, z), yaw, scale, None);
    }
    if theme.scene == Scene::Winter {
        put(Kind::Sleigh, Vec3::new(4.0, 17.0, -92.0), 0.0, 1.5, None);
    }
}
