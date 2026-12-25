use super::backs::BACKS;
use super::faces::FACES;
use super::hair::HAIR;
use super::hats::HATS;
use super::pants::PANTS;
use super::shirts::SHIRTS;
use super::shoes::SHOES;
use super::trails::TRAILS;
use super::{WEARS, Wear};

// `price` is in stars. The number of default colours is how many of its two the player can change
#[derive(Clone, Copy)]
pub struct Item {
    pub name: &'static str,
    pub price: u32,
    pub colors: &'static [u32],
}

pub const fn item(name: &'static str, price: u32, colors: &'static [u32]) -> Item {
    Item { name, price, colors }
}

const SLOTS: [(Wear, &str); WEARS] = [
    (Wear::Face, "FACE"),
    (Wear::Hair, "HAIR"),
    (Wear::Hat, "HAT"),
    (Wear::Shirt, "SHIRT"),
    (Wear::Pants, "PANTS"),
    (Wear::Shoes, "SHOES"),
    (Wear::Back, "BACK"),
    (Wear::Trail, "TRAIL"),
];

fn items(slot: Wear) -> Vec<Item> {
    match slot {
        Wear::Face => FACES.iter().map(|f| f.0).collect(),
        Wear::Hair => HAIR.iter().map(|h| h.0).collect(),
        Wear::Hat => HATS.iter().map(|h| h.0).collect(),
        Wear::Shirt => SHIRTS.iter().map(|s| s.item).collect(),
        Wear::Pants => PANTS.iter().map(|p| p.item).collect(),
        Wear::Shoes => SHOES.iter().map(|s| s.item).collect(),
        Wear::Back => BACKS.iter().map(|b| b.item).collect(),
        Wear::Trail | Wear::COUNT => TRAILS.iter().map(|t| t.0).collect(),
    }
}

// Where an item is in its slot, and the item
pub fn named(slot: Wear, name: &str) -> (u8, Item) {
    let found = items(slot).into_iter().enumerate().find(|(_, item)| item.name == name);
    found.map(|(i, item)| (i as u8, item)).unwrap_or_else(|| panic!("no {slot:?} is called {name}"))
}

// [{"slot":0,"name":"FACE","items":[{"name":"SMILE","price":0,"colors":["#1b1a20"]}]}], read once by the menus
pub fn json() -> String {
    let slots = SLOTS.into_iter().map(|(slot, name)| {
        let items = items(slot);
        let items = items.iter().map(|item| {
            let colors: Vec<String> = item.colors.iter().map(|c| format!("\"#{c:06x}\"")).collect();
            format!(r#"{{"name":"{}","price":{},"colors":[{}]}}"#, item.name, item.price, colors.join(","))
        });
        format!(r#"{{"slot":{},"name":"{name}","items":[{}]}}"#, slot as usize, items.collect::<Vec<_>>().join(","))
    });
    format!("[{}]", slots.collect::<Vec<_>>().join(","))
}
