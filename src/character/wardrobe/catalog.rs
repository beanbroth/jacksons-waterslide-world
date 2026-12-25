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

// The slots in `Wear` order
pub fn json(slots: &[(&str, Vec<Item>)]) -> String {
    let slots = slots.iter().enumerate().map(|(slot, (name, items))| {
        let items = items.iter().map(|item| {
            let colors: Vec<String> = item.colors.iter().map(|c| format!("\"#{c:06x}\"")).collect();
            format!(r#"{{"name":"{}","price":{},"colors":[{}]}}"#, item.name, item.price, colors.join(","))
        });
        format!(r#"{{"slot":{slot},"name":"{name}","items":[{}]}}"#, items.collect::<Vec<_>>().join(","))
    });
    format!("[{}]", slots.collect::<Vec<_>>().join(","))
}
