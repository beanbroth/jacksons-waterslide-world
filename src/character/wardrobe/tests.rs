use super::*;
use crate::character::rig::Pose;

const TRIANGLES: usize = 2_700;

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

fn drawn(wardrobe: &Wardrobe, meshes: &Meshes, outfit: &Outfit) -> (usize, usize) {
    let mut queue = Queue::new(meshes.0.len());
    wardrobe.draw(outfit, &Pose::default().solve(Affine3A::IDENTITY), &mut queue);
    let triangles = |(mesh, bucket): (usize, &Vec<_>)| meshes.0[mesh].indices.len() / 3 * bucket.len();
    (queue.buckets.iter().enumerate().map(triangles).sum(), queue.buckets.iter().map(Vec::len).sum())
}

#[test]
fn sizes() {
    let (meshes, wardrobe) = closet();
    let base = drawn(&wardrobe, &meshes, &Outfit::default());
    println!("default {base:?}, meshes {}", meshes.0.len());
    for slot in 0..WEARS {
        for item in 0..counts()[slot] {
            let mut outfit = Outfit::default();
            outfit.items[slot] = item as u8;
            let (triangles, instances) = drawn(&wardrobe, &meshes, &outfit);
            println!("{slot} {item} {} {instances}", triangles as i32 - base.0 as i32);
        }
    }
    for (name, models) in [
        ("faces", &wardrobe.faces), ("hair", &wardrobe.hair), ("tucked", &wardrobe.tucked), ("hats", &wardrobe.hats),
        ("shirts", &wardrobe.shirts), ("sleeves", &wardrobe.sleeves), ("legs", &wardrobe.legs), ("waists", &wardrobe.waists),
        ("shoes", &wardrobe.shoes), ("backs", &wardrobe.backs), ("rest", &vec![]),
    ] {
        println!("{name} {:?}", models.iter().map(|m| meshes.0[m.mesh.0 as usize].indices.len() / 3).collect::<Vec<_>>());
    }
    for m in [&wardrobe.head, &wardrobe.limb, &wardrobe.propeller, &wardrobe.fin, &wardrobe.straps] {
        println!("one {}", meshes.0[m.mesh.0 as usize].indices.len() / 3);
    }
    let _ = TRIANGLES;
}
