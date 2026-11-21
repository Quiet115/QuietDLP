use qdlp_core::palettes::*;
use serde_json::{Value, json};
fn vectors() -> Value {
    serde_json::from_str(include_str!("../../../spec/vectors/palettes.json")).unwrap()
}
#[test]
fn kotlin_hsv_hex_and_round_trip() {
    assert_eq!(hsv(0., 1., 1.), 0xffff0000);
    assert_eq!(hsv(120., 1., 1.), 0xff00ff00);
    assert_eq!(hsv(240., 1., 1.), 0xff0000ff);
    assert_eq!(hsv(200., 0.5, 0.), 0xff000000);
    let v = vectors();
    for c in v["roundTrip"].as_array().unwrap() {
        let c = c.as_u64().unwrap() as u32;
        let [h, s, v] = to_hsv(c);
        assert_eq!(hsv(h, s, v), c);
    }
    for pair in v["hex"].as_array().unwrap() {
        assert_eq!(
            parse_hex(pair[0].as_str().unwrap()),
            Some(pair[1].as_u64().unwrap() as u32)
        );
    }
    for text in v["invalidHex"].as_array().unwrap() {
        assert!(parse_hex(text.as_str().unwrap()).is_none());
    }
    assert_eq!(to_hex(0xffe2b857), "#E2B857");
}
#[test]
fn kotlin_presets_and_arbitrary_colors_choose_legible_text() {
    let presets = presets();
    assert_eq!(presets[0].id, "obsidian");
    assert_eq!(
        presets
            .iter()
            .map(|p| &p.id)
            .collect::<std::collections::HashSet<_>>()
            .len(),
        6
    );
    for p in &presets {
        let s = scheme(p);
        assert!(contrast(s.on_background, s.background) >= 7.);
        assert!(contrast(s.on_surface, s.surface) >= 7.);
        assert!(contrast(s.primary, s.background) >= 4.5);
        assert!(contrast(s.on_primary, s.primary) >= 4.5);
        assert!(contrast(s.muted, s.surface) >= 4.5);
    }
    let v = vectors();
    let picks = v["picks"].as_array().unwrap();
    for bg in picks {
        for sf in picks {
            for ac in picks.iter().step_by(3) {
                let p = from_colors(
                    "x",
                    "x",
                    bg.as_u64().unwrap() as u32,
                    sf.as_u64().unwrap() as u32,
                    ac.as_u64().unwrap() as u32,
                    ac.as_u64().unwrap() as u32,
                );
                let s = scheme(&p);
                for (a, b) in [
                    (s.on_background, s.background),
                    (s.on_surface, s.surface),
                    (s.muted, s.surface),
                    (s.on_primary, s.primary),
                    (s.on_primary_container, s.primary_container),
                ] {
                    assert!(contrast(a, b) >= 4.5, "{} {}", to_hex(a), to_hex(b));
                }
            }
        }
    }
}
#[test]
fn kotlin_custom_dark_mode_names_and_suggestions() {
    assert!(from_colors("a", "a", 0xff101010, 0xff202020, 0xffffffff, 0xffffffff).dark);
    assert!(!from_colors("a", "a", 0xfff5f5f5, 0xffffffff, 0xff000000, 0xff000000).dark);
    assert_eq!(from_colors("a", " ", 0, 0, 0, 0).name, "My palette");
    assert_eq!(from_colors("a", &"x".repeat(50), 0, 0, 0, 0).name.len(), 20);
    for dark in [true, false] {
        for hue in (0..360).step_by(30) {
            for tint in [0, 50, 100] {
                let c = suggest(dark, hue, (hue + 120) % 360, tint);
                let p = from_colors("x", "x", c[0], c[1], c[2], c[3]);
                let s = scheme(&p);
                assert!(contrast(s.on_background, s.background) >= 7.);
                assert!(contrast(s.primary, s.background) >= 4.5);
                assert!(contrast(s.on_primary, s.primary) >= 4.5);
            }
        }
    }
    assert_eq!(suggest(true, 900, -50, 500).len(), 4);
}

#[test]
fn desktop_adjusts_a_low_contrast_accent_and_rejects_unreadable_surfaces() {
    let source = from_colors(
        "night", "Night", 0xff101010, 0xff202020, 0xff212121, 0xff444444,
    );
    let style = source.desktop().unwrap();
    let color = |value: &str| u32::from_str_radix(&value[1..], 16).unwrap();
    assert_eq!(style.bg, "#101010");
    assert_eq!(style.surface, "#202020");
    assert_ne!(style.accent, "#212121");
    for background in [&style.bg, &style.surface] {
        assert!(contrast(color(&style.text), color(background)) >= 4.5);
        assert!(contrast(color(&style.accent), color(background)) >= 4.5);
    }
    assert!(contrast(color(&style.on_accent), color(&style.accent)) >= 4.5);
    assert!(
        from_colors("mixed", "Mixed", 0, 0xffffffff, 0xff005050, 0)
            .desktop()
            .is_none()
    );
}
#[test]
fn kotlin_custom_round_trip_legacy_and_explicit_limits() {
    let a = from_colors("c1", "Sea", 0xff0a1a2a, 0xff12263a, 0xff4fd1c5, 0xff8f9bff);
    let b = from_colors(
        "c2", "Cream", 0xfff5efe0, 0xffffffff, 0xff8a4b08, 0xff3b6ea5,
    );
    let rows = vec![a.clone(), b];
    assert_eq!(
        decode_custom(&encode_custom(&rows).unwrap())
            .unwrap()
            .palettes,
        rows
    );
    let old = decode_custom(&vectors()["old"].to_string()).unwrap();
    assert_eq!(old.palettes[0].id, "c9");
    assert!(old.palettes[0].dark);
    assert_eq!(old.palettes[0].name, "Old");
    assert!(decode_custom("nope").is_err());
    let d = decode_custom(
        &json!([{"id":"a","name":"A","bg":1,"surface":2,"accent":3,"accent2":4},{"id":"bad"}])
            .to_string(),
    )
    .unwrap();
    assert_eq!(d.palettes.len(), 1);
    assert_eq!(d.omitted, 1);
    let many = (0..13)
        .map(|n| from_colors(&format!("c{n}"), "n", 0, 0, 0, 0))
        .collect::<Vec<_>>();
    assert_eq!(encode_custom(&many), Err(PaletteError::TooMany));
    assert_eq!(
        encode_custom(&[a.clone(), a]),
        Err(PaletteError::DuplicateId)
    );
}
#[test]
fn kotlin_system_pairs_and_windows_wallpaper_adaptation() {
    assert_eq!(normalize_id(None), "obsidian");
    assert_eq!(normalize_id(Some("system")), "obsidian");
    assert_eq!(normalize_id(Some("wallpaper")), "obsidian");
    assert_eq!(normalize_id(Some("sky")), "sky");
    assert_eq!(normalize_id(Some("c1")), "c1");
    assert_eq!(
        effective_id("sunset", false, false, "obsidian", "paper", &[]),
        "sunset"
    );
    assert_eq!(
        effective_id("sky", true, true, "missing", "paper", &[]),
        "obsidian"
    );
    assert_eq!(
        effective_id("sky", false, true, "obsidian", "paper", &[]),
        "sky"
    );
    assert_eq!(
        effective_id("sky", true, true, "paper", "obsidian", &[]),
        "obsidian"
    );
    assert_eq!(
        effective_id("sky", true, false, "paper", "obsidian", &[]),
        "paper"
    );
    assert_eq!(
        effective_id("sky", true, true, "midnight", "sky", &[]),
        "midnight"
    );
    assert_eq!(
        effective_id("obsidian", true, false, "midnight", "sky", &[]),
        "sky"
    );
    let mut dark = presets()[0].clone();
    dark.id = "custom-dark".into();
    let mut light = presets()[4].clone();
    light.id = "custom-light".into();
    let custom = [dark, light];
    assert_eq!(
        effective_id("sky", true, true, "custom-dark", "custom-light", &custom),
        "custom-dark"
    );
    assert_eq!(
        effective_id("sky", true, false, "custom-dark", "custom-light", &custom),
        "custom-light"
    );
}

fn draft(name: &str, background: &str, surface: &str) -> DesktopPaletteDraft {
    DesktopPaletteDraft {
        name: name.into(),
        background: background.into(),
        surface: surface.into(),
        accent: "#4fd1c5".into(),
        accent2: "#8f9bff".into(),
    }
}

#[test]
fn authoring_applies_a_palette_and_moves_it_between_system_modes_atomically() {
    let settings = qdlp_core::settings::Settings::default()
        .updated(&json!({"follow_system_mode":true,"language":"es"}))
        .unwrap();
    let dark = settings
        .edit_desktop_palette(&DesktopPaletteChange::Save {
            id: None,
            draft: draft("  Mar de noche 🌊  ", "#101822", "#161f2b"),
        })
        .unwrap();
    let id = dark.values()["palette"].as_str().unwrap();
    assert_eq!(dark.values()["palette_dark"], id);
    assert_eq!(dark.values()["palette_light"], "paper");
    let palette = &dark.custom_desktop_palettes()[0];
    assert_eq!(palette.name, "Mar de noche 🌊");
    for base in [&palette.bg, &palette.surface] {
        assert!(contrast(parse_hex(base).unwrap(), parse_hex(&palette.text).unwrap()) >= 7.0);
    }

    let light = dark
        .edit_desktop_palette(&DesktopPaletteChange::Save {
            id: Some(id.into()),
            draft: draft("Mar de día", "#f6f4ed", "#ffffff"),
        })
        .unwrap();
    assert_eq!(light.values()["palette"], id);
    assert_eq!(light.values()["palette_dark"], "obsidian");
    assert_eq!(light.values()["palette_light"], id);
    assert_eq!(light.values()["language"], "es");
    let reopened: qdlp_core::settings::Settings =
        serde_json::from_value(serde_json::to_value(&light).unwrap()).unwrap();
    let removed = reopened
        .edit_desktop_palette(&DesktopPaletteChange::Remove { id: id.into() })
        .unwrap();
    assert_eq!(removed.values()["palette"], "obsidian");
    assert_eq!(removed.values()["palette_light"], "paper");
    assert!(removed.custom_desktop_palettes().is_empty());
}

#[test]
fn editor_preserves_legacy_and_unknown_rows_and_refuses_invalid_contrast() {
    let retained = json!([
        {"id":"c9","name":"Old","dark":true,"ah":25,"bh":220,"tint":40,"future":"retain"},
        {"id":"desktop-1","future":true},
        {"id":"mixed","name":"Mixed","bg":0,"surface":4294967295u64,"accent":42,"accent2":43},
    ]);
    let initial: qdlp_core::settings::Settings =
        serde_json::from_value(json!({"custom_palettes":retained.to_string()})).unwrap();
    assert_eq!(initial.editable_palettes().len(), 2);
    let valid = initial
        .edit_desktop_palette(&DesktopPaletteChange::Save {
            id: None,
            draft: draft("New", "#121520", "#181c20"),
        })
        .unwrap();
    assert_ne!(valid.values()["palette"], "desktop-1");
    let rows: Vec<serde_json::Value> =
        serde_json::from_str(valid.values()["custom_palettes"].as_str().unwrap()).unwrap();
    assert_eq!(&rows[..3], retained.as_array().unwrap());
    for (name, background, surface, error) in [
        (
            "Invalid",
            "#000000",
            "#ffffff",
            DesktopPaletteEditError::Contrast,
        ),
        (
            "Invalid",
            "#775533",
            "#776644",
            DesktopPaletteEditError::Contrast,
        ),
        (
            "Invalid",
            "url(x)",
            "#223344",
            DesktopPaletteEditError::Invalid,
        ),
        (
            "   ",
            "#111111",
            "#222222",
            DesktopPaletteEditError::Invalid,
        ),
    ] {
        assert_eq!(
            valid
                .edit_desktop_palette(&DesktopPaletteChange::Save {
                    id: None,
                    draft: draft(name, background, surface),
                })
                .err(),
            Some(error)
        );
    }
    assert_eq!(
        valid
            .edit_desktop_palette(&DesktopPaletteChange::Remove {
                id: "obsidian".into()
            })
            .err(),
        Some(DesktopPaletteEditError::Missing)
    );
}

#[test]
fn adding_at_capacity_keeps_every_saved_palette() {
    let definitions: Vec<_> = (1..=12)
        .map(|index| {
            from_colors(
                &format!("c{index}"),
                "Saved",
                0xff101218,
                0xff21242a,
                0xff456789,
                0xff546789,
            )
        })
        .collect();
    let text = encode_custom(&definitions).unwrap();
    let settings: qdlp_core::settings::Settings =
        serde_json::from_value(json!({"custom_palettes":text})).unwrap();
    assert_eq!(
        settings
            .edit_desktop_palette(&DesktopPaletteChange::Save {
                id: None,
                draft: draft("Extra", "#101213", "#202224"),
            })
            .err(),
        Some(DesktopPaletteEditError::Full)
    );
    assert_eq!(settings.values()["custom_palettes"], text);
}
