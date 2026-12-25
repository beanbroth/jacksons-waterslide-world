use super::*;
use crate::character::rig::Pose;
use crate::character::{Act, Drive, Puppet};
use std::collections::BTreeSet;

const CROWD: u32 = 2_000;

fn closet() -> (Meshes, Wardrobe) {
    let mut meshes = Meshes::default();
    let wardrobe = Wardrobe::new(&mut meshes);
    (meshes, wardrobe)
}

fn counts() -> [usize; WEARS] {
    [
        faces::FACES.len(),
        hair::HAIR.len(),
        hats::HATS.len(),
        shirts::SHIRTS.len(),
        pants::PANTS.len(),
        shoes::SHOES.len(),
        backs::BACKS.len(),
        trails::TRAILS.len(),
    ]
}

// Triangles and instances
fn drawn(wardrobe: &Wardrobe, meshes: &Meshes, outfit: &Outfit) -> (usize, usize) {
    let mut queue = Queue::new(meshes.0.len());
    wardrobe.draw(outfit, &Pose::default().solve(Affine3A::IDENTITY), &mut queue);
    let triangles = |(mesh, bucket): (usize, &Vec<_>)| meshes.0[mesh].indices.len() / 3 * bucket.len();
    (queue.buckets.iter().enumerate().map(triangles).sum(), queue.buckets.iter().map(Vec::len).sum())
}

#[test]
fn the_catalogue_reads_as_json_in_slot_order() {
    let (_, wardrobe) = closet();
    let text = wardrobe.catalog();
    let mut open = Vec::new();
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            _ if quoted => assert!(c.is_ascii_uppercase() || c.is_ascii_lowercase() || c.is_ascii_digit() || " -#".contains(c), "{c:?}"),
            '[' | '{' => open.push(c),
            ']' => assert_eq!(open.pop(), Some('[')),
            '}' => assert_eq!(open.pop(), Some('{')),
            _ => assert!(c.is_ascii_alphanumeric() || ":,".contains(c), "{c:?}"),
        }
    }
    assert!(open.is_empty() && !quoted);
    assert!(!text.contains(",]") && !text.contains(",}"));

    let names = ["FACE", "HAIR", "HAT", "SHIRT", "PANTS", "SHOES", "BACK", "TRAIL"];
    let slots: Vec<&str> = text.split("{\"slot\":").skip(1).collect();
    assert_eq!(slots.len(), WEARS);
    for (slot, part) in slots.iter().enumerate() {
        assert!(part.starts_with(&format!("{slot},\"name\":\"{}\"", names[slot])));
        assert_eq!(part.matches("\"price\":").count(), counts()[slot]);
    }
}

#[test]
fn everything_can_be_worn_and_pictured() {
    let (meshes, wardrobe) = closet();
    let pink = Rgb::hex(0xff4fa0);
    for (slot, count) in counts().into_iter().enumerate() {
        // An old save may name an item that is gone
        for item in (0..count).chain([255]) {
            let mut outfit = Outfit::default();
            outfit.items[slot] = item as u8;
            let (triangles, instances) = drawn(&wardrobe, &meshes, &outfit);
            assert!(triangles < 3_300 && instances <= 15, "{slot} {item}: {triangles} in {instances}");

            let mut queue = Queue::new(meshes.0.len());
            let view = wardrobe.icon(slot, item as u8, pink, pink, &mut queue);
            assert!(view.eye.is_finite() && view.eye.distance(view.target) > 0.1, "{slot} {item}");
        }
    }
    let (triangles, instances) = drawn(&wardrobe, &meshes, &Outfit::default());
    assert!(triangles < 1_800 && instances <= 8, "{triangles} in {instances}");
}

#[test]
fn the_crowd_is_varied_but_shares_few_meshes() {
    let (meshes, wardrobe) = closet();
    let counts = counts();
    let mut queue = Queue::new(meshes.0.len());
    let mut looks = BTreeSet::new();
    let mut triangles = 0;
    let mut instances = 0;
    for seed in 0..CROWD {
        let outfit = wardrobe.random(seed);
        assert_eq!(outfit, wardrobe.random(seed));
        assert!(outfit.items.iter().zip(counts).all(|(item, count)| (*item as usize) < count));
        looks.insert(outfit.items);
        let cost = drawn(&wardrobe, &meshes, &outfit);
        triangles += cost.0;
        instances += cost.1;
        assert!(cost.1 <= 14, "seed {seed}: {}", cost.1);
        wardrobe.draw(&outfit, &Pose::default().solve(Affine3A::IDENTITY), &mut queue);
    }
    assert!(looks.len() > 200);
    assert!(triangles / (CROWD as usize) < 2_300);
    assert!(instances / (CROWD as usize) <= 11);
    assert!(queue.buckets.iter().filter(|b| !b.is_empty()).count() <= 32);
}

#[test]
fn names_and_defaults_point_at_the_right_items() {
    assert_eq!(hats::HATS[hats::PROPELLED].0.name, "PROPELLER CAP");
    assert!([hair::HAIR[0].0, hats::HATS[0].0, shoes::SHOES[0].item, backs::BACKS[0].item].iter().all(|i| i.name == "NONE"));
    let start = Outfit::default();
    let worn = [faces::FACES[0].0, hair::HAIR[1].0, shirts::SHIRTS[0].item, pants::PANTS[0].item, trails::TRAILS[0].0];
    for (slot, item) in [Wear::Face, Wear::Hair, Wear::Shirt, Wear::Pants, Wear::Trail].into_iter().zip(worn) {
        for (color, own) in start.colors[slot as usize].iter().zip(item.colors) {
            assert_eq!(*color, Rgb::hex(*own), "{}", item.name);
        }
    }
}

#[test]
fn the_cast_is_dressed_and_pictured() {
    let (meshes, wardrobe) = closet();
    for who in [Cast::Jackson, Cast::Malcolm, Cast::Sarah, Cast::Dash] {
        let outfit = Outfit::of(who);
        let (triangles, instances) = drawn(&wardrobe, &meshes, &outfit);
        assert!(triangles < 5_500 && instances <= 17, "{who:?}: {triangles} in {instances}");
        let mut queue = Queue::new(meshes.0.len());
        let view = wardrobe.portrait(&outfit, &mut queue);
        assert!(view.eye.is_finite() && view.eye.distance(view.target) > 0.1);
    }
    let text = wardrobe.cast();
    assert!(Cast::PICK.iter().all(|who| text.contains(&format!("{who:?}").to_uppercase())));
    assert!(!text.contains("DASH") && !text.contains(",]") && text.starts_with("[{") && text.ends_with("}]"));
}

// Long hair on someone sliding and knocked over, who has the slide just under them
#[test]
fn long_hair_stays_off_the_slide() {
    // Metres, sliding and tumbling over, where any hair at all sinks in a little
    const DEEP: [f32; 2] = [0.01, 0.1];
    let (meshes, wardrobe) = closet();
    for who in [Cast::Jackson, Cast::Sarah, Cast::Dash] {
        let mut outfit = Outfit::of(who);
        let bare = Outfit { items: [0; WEARS], ..outfit };
        outfit.items[Wear::Hat as usize] = 0;
        let hair = Outfit { items: std::array::from_fn(|slot| if slot == Wear::Hair as usize { outfit.items[slot] } else { 0 }), ..outfit };
        let mut puppet = Puppet::new(who as u32);
        let mut worst = [0.0f32; 2];
        for (i, act) in [Act::Belly, Act::Tumble].into_iter().enumerate() {
            let drive = |t: f32| Drive {
                act,
                root: Affine3A::from_translation(Vec3::new(0.0, 0.17, t * 20.0)),
                velocity: Vec3::Z * 20.0,
                steer: (t * 1.7).sin(),
                ground: Vec3::new(0.0, 0.0, t * 20.0),
                up: Vec3::Y,
            };
            puppet.place(&drive(0.0));
            for frame in 1..600 {
                let t = frame as f32 / 60.0;
                puppet.step(&drive(t), 1.0 / 60.0);
                let low = |outfit: &Outfit| lowest(&wardrobe, &meshes, outfit, puppet.parts());
                // Whatever the body does itself is not the hair's doing
                worst[i] = worst[i].min(low(&hair) - low(&bare).min(0.0));
            }
        }
        assert!(worst.iter().zip(DEEP).all(|(low, deep)| *low > -deep), "{who:?}: {worst:?}");
    }
}

fn lowest(wardrobe: &Wardrobe, meshes: &Meshes, outfit: &Outfit, parts: &Parts) -> f32 {
    let mut queue = Queue::new(meshes.0.len());
    wardrobe.draw(outfit, parts, &mut queue);
    queue.buckets.iter().zip(&meshes.0).flat_map(|(bucket, mesh)| bucket.iter().map(move |instance| (instance, mesh))).fold(f32::MAX, |low, (instance, mesh)| {
        let row = glam::Vec4::from(instance.rows[1]);
        mesh.verts.iter().fold(low, |low, v| low.min(row.dot(Vec3::from(v.pos).extend(1.0))))
    })
}
