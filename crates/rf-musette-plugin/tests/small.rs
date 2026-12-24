//! Keep the controller interface in step with the instrument's own catalog.
use rf_musette_dsp::{
    parameters::{BASS_REGISTER, REGISTER, SPECS, bass_register_ranks, register_ranks},
    programs::PROGRAMS,
};
use serde_json::Value;
use std::collections::BTreeSet;

fn interface() -> Value {
    serde_json::from_str(include_str!("../../../package/metadata/small.json")).unwrap()
}

#[test]
fn all_small_symbols_have_three_distinct_optical_drawings() {
    let ui = interface();
    for symbol in ui["symbols"].as_array().unwrap() {
        let mut drawings = BTreeSet::new();
        for size in ["small", "medium", "large"] {
            let id = &symbol["id"];
            let svg = symbol[size]
                .as_str()
                .unwrap_or_else(|| panic!("{id} lacks {size}"));
            assert!(svg.starts_with("<svg ") && svg.ends_with("</svg>"));
            assert!(drawings.insert(svg), "{id} repeats its {size} drawing");
        }
    }
}

#[test]
fn program_cards_and_controls_cover_the_factory_instrument() {
    let ui = interface();
    let cards = ui["programs"]["items"].as_array().unwrap();
    assert_eq!(cards.len(), PROGRAMS.len());
    for program in PROGRAMS {
        assert!(cards.iter().any(|card| card["program"] == program.id));
    }
    let mut controls = BTreeSet::new();
    for page in ui["pages"].as_array().unwrap() {
        for control in page["controls"].as_array().unwrap() {
            assert!(controls.insert(control["parameter"].as_str().unwrap()));
        }
    }
    assert_eq!(controls, SPECS.iter().map(|spec| spec.id).collect());
}

#[test]
fn register_frames_follow_choice_order_and_show_the_open_ranks() {
    let ui = interface();
    let symbols = ui["symbols"].as_array().unwrap();
    let play = ui["pages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|page| page["page"] == "play")
        .unwrap();
    let sections = ui["home"]["sections"].as_array().unwrap();
    assert_eq!(sections[0]["controls"][0]["parameter"], SPECS[REGISTER].id);
    assert_eq!(
        sections[1]["controls"][0]["parameter"],
        SPECS[BASS_REGISTER].id
    );
    let mut bindings = BTreeSet::new();
    for section in sections {
        for control in section["controls"].as_array().unwrap() {
            let id = control["parameter"].as_str().unwrap();
            assert!(SPECS.iter().any(|spec| spec.id == id));
            assert!(bindings.insert(id), "duplicate Home binding {id}");
        }
    }
    for index in [REGISTER, BASS_REGISTER] {
        let spec = &SPECS[index];
        let control = play["controls"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["parameter"] == spec.id)
            .unwrap();
        let frames = control["frames"].as_array().unwrap();
        assert_eq!(frames.len(), spec.choices.len());
        let mut seen = BTreeSet::new();
        for (frame, &(value, name)) in frames.iter().zip(spec.choices) {
            let id = if index == REGISTER {
                name.to_ascii_lowercase()
            } else {
                format!("bass-{}", value + 1)
            };
            assert_eq!(frame, &format!("@{id}"));
            let symbol = symbols.iter().find(|s| s["id"] == id).unwrap();
            let ranks = if index == REGISTER {
                register_ranks(value as usize)
            } else {
                bass_register_ranks(value as usize)
            }
            .unwrap();
            // Each dot starts at its left edge in the 40-unit register drawing.
            // Treble ranks run low, flat, middle, sharp, high. Bass runs 16' to 2'.
            let dot_origins = if index == REGISTER {
                ["17.25 32", "8.25 20", "17.25 20", "26.25 20", "17.25 8"]
            } else {
                ["18 32", "18 24", "30 20", "18 16", "18 8"]
            };
            for size in ["small", "medium", "large"] {
                let drawing = symbol[size].as_str().unwrap();
                let origins = match (index == REGISTER, size) {
                    (true, "medium") => ["17 32", "8 20", "17 20", "26 20", "17 8"],
                    (true, "large") => ["17.4 32", "8.4 20", "17.4 20", "26.4 20", "17.4 8"],
                    (false, "medium") => ["18 33.5", "18 24.5", "30.25 20", "18 15.5", "18 6.5"],
                    _ => dot_origins,
                };
                for (origin, sounding) in origins.into_iter().zip(ranks) {
                    assert_eq!(
                        drawing.contains(&format!("M{origin}a")),
                        sounding,
                        "{name} ({size}) at {origin}"
                    );
                }
                assert!(seen.insert(drawing), "{name} repeats another register");
            }
        }
    }
}
