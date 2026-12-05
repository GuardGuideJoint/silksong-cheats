//! silksong-cheats weights table (build xhc2-e3f2b8).

pub const BUILD: &str = "xhc2-e3f2b8";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 8),
    ("misc", 4),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-xhc2-e3f2b8
