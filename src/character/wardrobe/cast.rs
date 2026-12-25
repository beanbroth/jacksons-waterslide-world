use super::Outfit;

// Ready-made people. Mirrored by CAST in web/js/cast.js
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cast {
    Jackson,
    Malcolm,
    Sarah,
    // Says hello on the loading screen
    Dash,
}

impl Outfit {
    pub fn of(_who: Cast) -> Self {
        Self::default()
    }
}
