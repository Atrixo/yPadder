use super::super::tests::{expected, fixture};
use super::*;
use serde_json::{Value, json};
use yp_model::ids::{parse_control, parse_output};
use yp_model::mapping::{Binding, Macro, MacroRepeat, MacroStep};

#[test]
fn every_game_survives_native_roundtrip_and_matches_its_preview() {
    let source = parse_catalog(EMBEDDED).unwrap();
    assert!(source.profiles.len() >= 20);
    for game in source.profiles {
        let m = game.mapping("Kopie").unwrap();
        let data = preview(&m);
        let back = parse(&data.text).unwrap();
        assert_eq!(to_toml(&m), to_toml(&back));
        assert_eq!(m.bindings.len(), data.profile.bindings.len());
        assert_eq!(data.profile.id, "");
    }
}

#[test]
fn game_test_badge_requires_evidence() {
    let mut source: Value = serde_json::from_str(EMBEDDED).unwrap();
    let info = &mut source["profiles"][0]["details"];
    info["tested"] = json!(true);
    info["protocol"] = json!(" ");
    assert!(parse_catalog(&source.to_string()).is_err());
    source["profiles"][0]["details"]["protocol"] = json!("Test run 123");
    assert!(parse_catalog(&source.to_string()).is_ok());
}

#[test]
fn checked_catalog_is_cached_locally_and_rejects_bad_downloads() {
    let dir = tempfile::tempdir().unwrap();
    let mut source: Value = serde_json::from_str(EMBEDDED).unwrap();
    let base = catalog(dir.path()).unwrap().revision;
    source["revision"] = json!(base + 1);
    update(dir.path(), &source.to_string()).unwrap();
    assert!(update(dir.path(), EMBEDDED).is_err());
    source["revision"] = json!(base + 2);
    for output in [
        "action:keyboard",
        "key:MetaLeft",
        "macro:4",
        "layer:1:hold",
        "scancode:0xff",
    ] {
        source["profiles"][0]["bindings"][0]["outputs"] = json!([output]);
        assert!(update(dir.path(), &source.to_string()).is_err());
    }
    assert_eq!(catalog(dir.path()).unwrap().revision, base + 1);
    assert!(parse_catalog(&" ".repeat(MAX_BYTES + 1)).is_err());
    fs::write(dir.path().join("catalog.json"), "corrupt").unwrap();
    assert_eq!(catalog(dir.path()).unwrap().revision, base);
}

#[test]
fn sharing_is_offline_and_copies_never_change_active_profile() {
    let (_dir, core) = fixture();
    let mut m = crate::templates::build("desktop", "user@example.org").unwrap();
    m.macros.push(Macro {
        name: "C:/private/secret".into(),
        repeat: MacroRepeat::Toggle,
        steps: vec![MacroStep::Wait(100)],
    });
    m.bindings[0].note = "private-note".into();
    m.bindings[0].action_name = "action-name".into();
    let p = core.create(m.clone(), vec![]).unwrap();
    let saved = to_toml(&core.store.load(&p.id).unwrap().0);
    assert!(saved.contains("private-note") && saved.contains("action-name"));
    let anonymous = to_toml(&outgoing(&core, &expected(&p), false, false).unwrap());
    assert!(!anonymous.contains("private-note") && !anonymous.contains("action-name"));
    let exported = outgoing(&core, &expected(&p), true, false).unwrap();
    let data = preview(&exported);
    assert!(!data.text.contains("private-note") && data.text.contains("action-name"));
    assert!(!data.text.contains("example.org") && !data.text.contains("secret"));
    assert_eq!(data.warnings.len(), 3);
    assert!(import(&core, &data.text, "Kopie", false).is_err());
    assert_eq!(core.store.list().len(), 1);
    for enabled in [false, true] {
        core.shared.set_enabled(enabled);
        let id = import(&core, &data.text, "Kopie", true).unwrap();
        assert_ne!(id, p.id);
        assert_eq!(core.current_id(), Some(p.id.clone()));
        assert_eq!(core.shared.enabled(), enabled);
        let loaded = core.store.load(&id).unwrap().0;
        assert_eq!(loaded.macros, exported.macros);
        assert_eq!(loaded.bindings, exported.bindings);
    }
    assert_eq!(core.store.list().len(), 3);
    assert_eq!(core.store.load(&p.id).unwrap().0.name, m.name);
    let mut stale = expected(&p);
    stale.revision += 1;
    assert!(outgoing(&core, &stale, false, false).is_err());
}

#[test]
fn native_import_rejects_damaged_or_unsafe_files() {
    let mut m = Mapping {
        name: "Test".into(),
        ..Default::default()
    };
    m.add(Binding::new(
        parse_control("button.south").unwrap(),
        [parse_output("key:Space").unwrap()],
    ));
    let text = to_toml(&m);
    assert!(parse(&text).is_ok());
    assert!(parse(&text.replace("key:Space", "key:not-real")).is_err());
    assert!(parse(&text.replace("button.south", "button.invalid")).is_err());
    assert!(parse(&text.replace("version = 1", "version = 99")).is_err());
    assert!(parse(&format!("exe = 'program'\n{text}")).is_err());
    assert!(parse(&" ".repeat(MAX_BYTES + 1)).is_err());
    m.macros.push(Macro {
        steps: vec![MacroStep::Wait(1); MAX_MACRO_STEPS + 1],
        ..Default::default()
    });
    assert!(parse(&to_toml(&m)).is_err());
}

#[test]
fn snippets_stay_local_by_default_and_shared_text_requires_review() {
    let (_dir, core) = fixture();
    let mut m = Mapping {
        name: "local".into(),
        one_handed_ms: Some(1250),
        ..Default::default()
    };
    m.add(
        Binding::new(parse_control("button.south").unwrap(), [Output::Text])
            .with_snippet("Grüße aus Köln".into()),
    );
    let p = core.create(m.clone(), vec![]).unwrap();
    let local = core.store.load(&p.id).unwrap().0;
    assert_eq!(local, m);
    let public = outgoing(&core, &expected(&p), true, false).unwrap();
    assert!(public.bindings.is_empty());
    assert!(!to_toml(&public).contains("Köln"));
    let included = outgoing(&core, &expected(&p), false, true).unwrap();
    let text = to_toml(&included);
    assert!(text.contains("Köln"));
    assert!(import(&core, &text, "copy", false).is_err());
    let id = import(&core, &text, "copy", true).unwrap();
    assert_eq!(core.store.load(&id).unwrap().0.bindings, m.bindings);
    assert_eq!(core.current_id(), Some(p.id));
    let mut invalid = m;
    invalid.bindings[0].toggle = true;
    assert!(parse(&to_toml(&invalid)).is_err());
    invalid.bindings[0].toggle = false;
    invalid.bindings[0].snippet = "bad\nline".into();
    assert!(parse(&to_toml(&invalid)).is_err());
}
