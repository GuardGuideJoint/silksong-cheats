//! silksong-cheats weights table (build xhc2-e3f2b8).

pub const BUILD: &str = "xhc2-e3f2b8";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 7),
    ("misc", 8),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-xhc2-e3f2b8
