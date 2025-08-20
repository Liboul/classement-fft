use serde::{Deserialize, Serialize};

/// Représente une entrée du palmarès d'un joueur
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PalmaresEntry {
    /// Issue du match : "V" pour victoire, "D" pour défaite
    pub issue: String,
    /// Classement de l'adversaire
    pub adv: String,
}

impl PalmaresEntry {
    pub fn new(issue: &str, adv: &str) -> Self {
        Self {
            issue: issue.to_string(),
            adv: adv.to_string(),
        }
    }
}

/// Ordre des échelons FFT 2025 (du plus faible au plus fort)
pub const ECHELONS_ORDER: &[&str] = &[
    "40", "30/5", "30/4", "30/3", "30/2", "30/1", "30",
    "15/5", "15/4", "15/3", "15/2", "15/1", "15",
    "5/6", "4/6", "3/6", "2/6", "1/6", "0",
    "-2/6", "-4/6", "-15",
];

/// Index des échelons pour calculs rapides
pub fn get_rank_index() -> std::collections::HashMap<String, usize> {
    ECHELONS_ORDER
        .iter()
        .enumerate()
        .map(|(i, &echelon)| (echelon.to_string(), i))
        .collect()
}

/// Seuils et nombre max de victoires par échelon (hommes 2025)
pub const MEN_THRESHOLDS: &[(&str, (u32, u32))] = &[
    ("30", (285, 8)),
    ("15/5", (305, 8)),
    ("15/4", (315, 8)),
    ("15/3", (325, 8)),
    ("15/2", (335, 8)),
    ("15/1", (360, 8)),
    ("15", (420, 9)),
    ("5/6", (435, 9)),
    ("4/6", (435, 9)),
    ("3/6", (475, 10)),
    ("2/6", (505, 10)),
    ("1/6", (550, 11)),
    ("0", (610, 12)),
    ("-2/6", (765, 15)),
    ("-4/6", (865, 17)),
    ("-15", (930, 19)),
];

/// Barème FFT points/victoire
pub fn points_victoire_par_diff(diff: i32) -> u32 {
    match diff {
        diff if diff >= 2 => 120,
        1 => 90,
        0 => 60,
        -1 => 30,
        -2 => 20,
        -3 => 15,
        _ => 0, // diff <= -4
    }
}

/// Barème officiel FFT pour les bonus de victoires
pub const BONUS_3EME_SERIE: &[(u32, u32)] = &[
    (7, 1),   // score 0-7 → +1 victoire
    (14, 2),  // score 8-14 → +2 victoires
    (22, 3),  // score 15-22 → +3 victoires
    (29, 4),  // score 23-29 → +4 victoires
    (39, 5),  // score 30-39 → +5 victoires
    (u32::MAX, 6), // score 40+ → +6 victoires
];

pub const BONUS_2EME_SERIE_POSITIVE: &[(u32, u32)] = &[
    (7, 1),   // score 0-7 → +1 victoire
    (14, 2),  // score 8-14 → +2 victoires
    (22, 3),  // score 15-22 → +3 victoires
    (29, 4),  // score 23-29 → +4 victoires
    (39, 5),  // score 30-39 → +5 victoires
    (u32::MAX, 6), // score 40+ → +6 victoires
];

/// Définition des séries
pub const TROISIEME_SERIE: &[&str] = &[
    "30", "30/5", "30/4", "30/3", "30/2", "30/1",
    "15/5", "15/4", "15/3", "15/2", "15/1", "15"
];

pub const DEUXIEME_SERIE_POSITIVE: &[&str] = &[
    "5/6", "4/6", "3/6", "2/6", "1/6", "0", "-2/6", "-4/6", "-15"
];
