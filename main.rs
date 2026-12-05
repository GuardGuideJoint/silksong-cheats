//! silksong-cheats weights table (build xhc2-e3f2b8).

pub const BUILD: &str = "xhc2-e3f2b8";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 4),
    ("utils", 1),
    ("misc", 7),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-xhc2-e3f2b8
