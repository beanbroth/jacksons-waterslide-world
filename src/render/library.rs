use super::mesh::Vertex;
use super::{MeshData, MeshId, Meshes, Stuff};
use crate::core::Rgb;
use glam::Vec3;

const MAGIC: &[u8] = b"JWP1";
const NAMELESS: &str = "a model pack ends too soon";

// Too thin, or too far under the slide, for anyone to miss their shadows, which would cost a draw each
const NO_SHADOW: &[&str] = &["steel_beam", "steel_brace", "steel_joint", "steel_leg", "board", "boost_chevron", "pennant", "lights", "wreath", "lamp_post", "bench"];
// Always built round a plain shaft of the same size, whose one shadow does for all of them
const HOUSES: &[&str] = &["brownstone", "redbrick", "bakery", "walkup", "corner", "rowhouses", "cafe", "market", "shops"];

// A model from web/models, with its corners in its own space
#[derive(Clone, Copy, Debug)]
pub struct Model {
    pub mesh: MeshId,
    pub low: Vec3,
    pub high: Vec3,
}

// Every model the game downloads, by the name its recipe gives it
#[derive(Default)]
pub struct Library(Vec<(String, Model)>);

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> &'a [u8] {
        let (taken, rest) = self.0.split_at_checked(count).expect(NAMELESS);
        self.0 = rest;
        taken
    }

    fn u8(&mut self) -> u8 {
        self.take(1)[0]
    }

    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.take(2).try_into().expect(NAMELESS))
    }

    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().expect(NAMELESS))
    }

    fn vec3(&mut self) -> Vec3 {
        Vec3::from_array(std::array::from_fn(|_| f32::from_bits(self.u32())))
    }
}

impl Library {
    // Packs written by tools/models/pack.py, end to end
    pub fn read(packs: &[u8], meshes: &mut Meshes) -> Self {
        let mut reader = Reader(packs);
        let mut models = Vec::new();
        while !reader.0.is_empty() {
            assert!(reader.take(4) == MAGIC, "not a model pack");
            for _ in 0..reader.u32() {
                let length = reader.u8() as usize;
                let name = String::from_utf8_lossy(reader.take(length)).into_owned();
                let (low, size) = (reader.vec3(), reader.vec3());
                let (colors, verts, indices) = (reader.u8() as usize, reader.u16() as usize, reader.u32() as usize);
                let palette = reader.take(colors * 6).chunks_exact(6).map(|part| {
                    let [r, g, b, kind, gloss, glow] = part else { unreachable!() };
                    let color = Rgb([*r, *g, *b, *kind]);
                    let stuff = Stuff::of(&name, color, kind & 3 > 0, kind >> 2, *glow as f32 / 255.0);
                    (color.0, [*gloss, *glow, 0, stuff as u8])
                });
                let palette: Vec<_> = palette.collect();
                let verts = (0..verts).map(|_| {
                    let at = Vec3::from_array(std::array::from_fn(|_| reader.u16() as f32 / 65535.0));
                    let normal = [reader.u8() as i8, reader.u8() as i8, reader.u8() as i8, 0];
                    let (color, look) = palette[reader.u8() as usize];
                    Vertex { pos: (low + at * size).to_array(), normal, color, look }
                });
                let verts = verts.collect();
                let indices = (0..indices).map(|_| reader.u16()).collect();
                let shadeless = NO_SHADOW.contains(&name.as_str()) || HOUSES.contains(&name.as_str());
                models.push((name, Model { mesh: meshes.add(MeshData { verts, indices, shadeless }), low, high: low + size }));
            }
        }
        Self(models)
    }

    pub fn get(&self, name: &str) -> Model {
        self.0.iter().find(|m| m.0 == name).unwrap_or_else(|| panic!("no model called {name}")).1
    }
}

#[cfg(test)]
impl Library {
    pub fn from_disk(meshes: &mut Meshes) -> Self {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/web/models");
        let mut packs = Vec::new();
        for file in std::fs::read_dir(folder).unwrap() {
            packs.extend(std::fs::read(file.unwrap().path()).unwrap());
        }
        Self::read(&packs, meshes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_read_back_whole() {
        let mut meshes = Meshes::default();
        let library = Library::from_disk(&mut meshes);
        assert!(!library.0.is_empty());
        for (name, model) in &library.0 {
            let mesh = &meshes.0[model.mesh.0 as usize];
            assert!(!mesh.indices.is_empty(), "{name} is empty");
            assert!(mesh.indices.iter().all(|&i| (i as usize) < mesh.verts.len()), "{name} points past its vertices");
            assert_eq!(library.0.iter().filter(|m| m.0 == *name).count(), 1, "two models are called {name}");
        }
    }
}
