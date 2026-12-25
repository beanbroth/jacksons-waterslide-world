use super::*;
use crate::character::rig::Pose;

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
fn sizes() {
    let (meshes, wardrobe) = closet();
    for slot in 0..WEARS {
        let mut worst = (0, 0, 0);
        for item in 0..counts()[slot] {
            let mut outfit = Outfit::default();
            outfit.items[slot] = item as u8;
            let (triangles, instances) = drawn(&wardrobe, &meshes, &outfit);
            worst = worst.max((triangles, instances, item));
        }
        println!("slot {slot} worst {worst:?}");
    }
    let crowd: Vec<_> = (0..3000).map(|seed| drawn(&wardrobe, &meshes, &wardrobe.random(seed))).collect();
    println!("crowd mean {} max {:?} instances {:?}", crowd.iter().map(|c| c.0).sum::<usize>() / 3000, crowd.iter().max(), crowd.iter().map(|c| c.1).max());
    let mut queue = Queue::new(meshes.0.len());
    for seed in 0..3000 {
        wardrobe.draw(&wardrobe.random(seed), &Pose::default().solve(Affine3A::IDENTITY), &mut queue);
    }
    for (name, models) in [("faces", &wardrobe.faces), ("hair", &wardrobe.hair), ("tucked", &wardrobe.tucked), ("hats", &wardrobe.hats), ("shirts", &wardrobe.shirts), ("sleeves", &wardrobe.sleeves), ("legs", &wardrobe.legs), ("waists", &wardrobe.waists), ("shoes", &wardrobe.shoes), ("backs", &wardrobe.backs)] {
        println!("slot {name} {:?}", models.iter().map(|m| meshes.0[m.mesh.0 as usize].indices.len() / 3).collect::<Vec<_>>());
    }
    for m in [&wardrobe.head, &wardrobe.limb, &wardrobe.propeller, &wardrobe.fin, &wardrobe.straps] {
        println!("slot one {}", meshes.0[m.mesh.0 as usize].indices.len() / 3);
    }
    println!("crowd meshes {}", queue.buckets.iter().filter(|b| !b.is_empty()).count());
    println!("{}", wardrobe.catalog());
}
