//! 進度列與完成列的動詞（現在式, 過去式）；清單為 ommd 自訂，依字母序。

use rand::seq::SliceRandom;

pub(super) const VERBS: &[(&str, &str)] = &[
    ("Aligning", "Aligned"),
    ("Assembling", "Assembled"),
    ("Banking", "Banked"),
    ("Boosting", "Boosted"),
    ("Calibrating", "Calibrated"),
    ("Charting", "Charted"),
    ("Climbing", "Climbed"),
    ("Cruising", "Cruised"),
    ("Drafting", "Drafted"),
    ("Fueling", "Fueled"),
    ("Gliding", "Glided"),
    ("Mapping", "Mapped"),
    ("Navigating", "Navigated"),
    ("Piloting", "Piloted"),
    ("Plotting", "Plotted"),
    ("Polishing", "Polished"),
    ("Routing", "Routed"),
    ("Scouting", "Scouted"),
    ("Soaring", "Soared"),
    ("Steering", "Steered"),
    ("Surveying", "Surveyed"),
    ("Taxiing", "Taxied"),
    ("Tuning", "Tuned"),
];

fn pick() -> (&'static str, &'static str) {
    VERBS.choose(&mut rand::thread_rng()).copied().unwrap_or(VERBS[0])
}

/// 進度列的動詞。
pub(super) fn present() -> &'static str {
    pick().0
}

/// 完成列的動詞；與進度列各自挑選。
pub(super) fn past() -> &'static str {
    pick().1
}
