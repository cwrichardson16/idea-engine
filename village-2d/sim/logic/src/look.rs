//! Roof and gold grade tables from `village/logic/src/look.rs`. The scenery
//! (forest, river, fog, `World`) is engine drawing and is not linked. `paint`
//! checks these tables against `art/custom/*.glb`.

pub const MUTED: &[(&str, &str)] = &[
    ("roof", "#f2a77e"),
    ("roof_dark", "#dc8965"),
    ("roof_blue", "#8dbcdc"),
    ("gold", "#f8d560"),
    ("gold_dark", "#e2b549"),
];

pub const PAINTED: &[(&str, &[(u32, &str)])] = &[
    ("ballista_base", &[(3, "roof_dark")]),
    ("barracks", &[(5, "roof"), (6, "roof_dark"), (11, "gold")]),
    ("keep_1", &[(4, "roof_dark"), (8, "roof"), (10, "gold")]),
    ("keep_2", &[(4, "roof_dark"), (8, "roof"), (10, "gold")]),
    ("keep_3", &[(4, "roof_dark"), (8, "gold"), (11, "roof")]),
    ("lodge", &[(6, "roof_blue"), (12, "gold")]),
    ("mint", &[(5, "gold"), (6, "gold_dark")]),
    ("muster", &[(4, "gold")]),
    ("treasury", &[(5, "roof"), (6, "roof_dark"), (9, "gold"), (10, "gold_dark")]),
    ("watchtower", &[(5, "roof"), (6, "roof_dark")]),
];

pub const DEFENCES: &[(&str, &[(u32, &str)])] = &[
    ("ballista_base", &[(0, "mortar"), (1, "stone"), (2, "stone_dark"), (3, "roof_dark"), (4, "wood_dark"), (5, "wood"), (6, "iron")]),
    ("ballista_top", &[(0, "wood"), (1, "wood_dark"), (2, "iron"), (3, "plaster"), (4, "banner")]),
    (
        "watchtower",
        &[
            (0, "stone_dark"),
            (1, "mortar"),
            (2, "stone"),
            (3, "wood"),
            (4, "wood_dark"),
            (5, "roof"),
            (6, "roof_dark"),
            (7, "banner"),
            (8, "plaster"),
        ],
    ),
];

pub const PAINTED_PALETTE: &[(&str, &str)] = &[
    ("stone", "#b9ae9b"),
    ("stone_dark", "#958a7a"),
    ("mortar", "#8e8273"),
    ("plaster", "#cdc0a8"),
    ("wood", "#8a6a4e"),
    ("wood_dark", "#5e4636"),
    ("roof", "#7884a0"),
    ("roof_dark", "#5a6580"),
    ("banner", "#b04a3e"),
    ("iron", "#4a4c52"),
];

#[derive(Clone, Debug, Default)]
pub struct MaterialOverride {
    pub material: u32,
    pub color: Option<[f32; 4]>,
}

fn hex(s: &str) -> [f32; 4] {
    let h = s.trim_start_matches('#');
    let n = u32::from_str_radix(h, 16).unwrap_or(0);
    let (r, g, b) = ((n >> 16) & 255, (n >> 8) & 255, n & 255);
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0]
}

/// The muted overrides for one model (`name` or `name.model`).
pub fn muted(model: &str) -> Vec<MaterialOverride> {
    let model = model.strip_suffix(".model").unwrap_or(model);
    let (mats, palette) = match DEFENCES.iter().find(|(m, _)| *m == model) {
        Some((_, mats)) => (*mats, PAINTED_PALETTE),
        None => match PAINTED.iter().find(|(m, _)| *m == model) {
            Some((_, mats)) => (*mats, MUTED),
            None => return Vec::new(),
        },
    };
    mats.iter()
        .filter_map(|&(i, name)| {
            let (_, color) = palette.iter().find(|(n, _)| *n == name)?;
            Some(MaterialOverride { material: i, color: Some(hex(color)), ..Default::default() })
        })
        .collect()
}
