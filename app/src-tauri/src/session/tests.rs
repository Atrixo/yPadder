use super::*;
use crate::{Store, templates};
use serde_json::{Value, json};
use std::sync::Barrier;
use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder, mock_context, noop_assets};

pub(super) fn fixture() -> (tempfile::TempDir, Core) {
    let dir = tempfile::tempdir().unwrap();
    let core = Core {
        store: Store::new(dir.path().join("profiles")),
        settings_path: dir.path().join("settings.toml"),
        current: Default::default(),
        settings: Default::default(),
        shared: Default::default(),
        recent: Default::default(),
        switch_log: Default::default(),
        locked: Default::default(),
    };
    (dir, core)
}

pub(super) fn expected(p: &ProfileView) -> Expected {
    Expected {
        id: p.id.clone(),
        revision: p.revision,
    }
}

fn create(core: &Core, name: &str) -> ProfileView {
    core.create(
        Mapping {
            name: name.into(),
            ..Mapping::default()
        },
        vec![],
    )
    .unwrap()
}

#[test]
fn edit_racing_auto_switch_cannot_republish_old_mapping() {
    let (_dir, core) = fixture();
    let b = create(&core, "B");
    let a = create(&core, "A");
    let barrier = Barrier::new(2);
    std::thread::scope(|scope| {
        let writer = scope.spawn(|| {
            edit(&core, &expected(&a), |m| {
                barrier.wait();
                m.name = "Edited A".into();
                Ok(())
            })
        });
        barrier.wait();
        let (active, info) = core
            .auto_switch(&b.id, "game.exe".into(), Selection::Rule { number: 2 })
            .unwrap()
            .unwrap();
        assert_eq!(active.selection, Selection::Rule { number: 2 });
        assert_eq!(info.from_name.as_deref(), Some("Edited A"));
        let saved = writer.join().unwrap().unwrap();
        assert!(saved.revision < active.revision);
        assert!(edit(&core, &expected(&saved), |_| panic!()).is_err());
    });
    assert_eq!(core.store.load(&a.id).unwrap().0.name, "Edited A");
    assert_eq!(core.current_id(), Some(b.id.clone()));
    assert_eq!(
        core.shared.published_mapping().unwrap(),
        core.store.load(&b.id).unwrap().0
    );
    core.open(&a.id).unwrap();
    assert!(edit(&core, &expected(&a), |_| panic!()).is_err());
}

#[test]
fn pin_only_after_successful_open() {
    let (_dir, core) = fixture();
    let p = create(&core, "A");
    create(&core, "B");
    assert!(core.open_with_lock("missing", true).is_err());
    assert!(!core.locked());
    core.open_with_lock(&p.id, true).unwrap();
    assert!(
        core.auto_switch("b", "game.exe".into(), Selection::Default)
            .unwrap()
            .is_none()
    );
    assert_eq!(core.current_id(), Some(p.id));
}

#[test]
fn history_is_retryable_on_both_write_failures() {
    let (_dir, core) = fixture();
    let p = create(&core, "A");
    let mut current = edit(&core, &expected(&p), |m| {
        m.name = "Edited".into();
        Ok(())
    })
    .unwrap();
    for (back, name) in [(true, "A"), (false, "Edited")] {
        let tmp = core.store.dir().join("a.tmp");
        std::fs::create_dir(&tmp).unwrap();
        assert!(step(&core, &expected(&current), back).is_err());
        assert_eq!(core.current_name().unwrap(), current.name);
        assert_eq!(core.store.load("a").unwrap().0.name, current.name);
        std::fs::remove_dir(&tmp).unwrap();
        current = step(&core, &expected(&current), back).unwrap();
        assert_eq!(current.name, name);
    }
}

#[test]
fn desktop_edits_only_affect_the_new_profile() {
    let (_dir, core) = fixture();
    let a = create(&core, "Demo");
    let desktop = core
        .create(templates::build("desktop", "Desktop").unwrap(), vec![])
        .unwrap();
    assert!(edit(&core, &expected(&a), |_| panic!()).is_err());
    edit(&core, &expected(&desktop), |m| {
        m.name = "Edited".into();
        Ok(())
    })
    .unwrap();
    assert_eq!(core.store.load(&a.id).unwrap().0.name, "Demo");
    assert_eq!(core.store.load(&desktop.id).unwrap().0.name, "Edited");
}

#[test]
fn ipc_requires_the_expected_revision_and_applies_both_directions_atomically() {
    let (_dir, core) = fixture();
    let mut mapping = Mapping::default();
    mapping
        .add_layer(yp_model::mapping::Layer::new("Second"))
        .unwrap();
    let p = core.create(mapping, vec![]).unwrap();
    let app = mock_builder()
        .manage(core)
        .invoke_handler(tauri::generate_handler![
            commands::set_binding,
            commands::current_profile,
            commands::set_radial,
            commands::replace_bindings
        ])
        .build(mock_context(noop_assets()))
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let invoke = |cmd: &str, body: Value| {
        get_ipc_response(
            &window,
            tauri::webview::InvokeRequest {
                cmd: cmd.into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                url: "http://tauri.localhost".parse().unwrap(),
                body: tauri::ipc::InvokeBody::Json(body),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.into(),
            },
        )
        .map(|body| body.deserialize::<Value>().unwrap())
    };
    let token = json!({"id": p.id, "revision": p.revision});
    let binding = json!({"control":"button.south", "trigger":"press", "toggle":false, "layer":0, "outputs":["layer:1:switch"]});
    let mut back = json!({"control":"button.south", "trigger":"press", "toggle":false, "layer":1, "outputs":["layer:7:switch"]});
    assert!(invoke("set_binding", json!({"binding":binding})).is_err());
    assert!(
        invoke(
            "set_binding",
            json!({"expected":token,"binding":binding,"back":back})
        )
        .is_err()
    );
    assert!(
        invoke(
            "replace_bindings",
            json!({"expected":token,"controls":["button.touchpad"],"layer":0,"bindings":[binding]})
        )
        .is_err()
    );
    let unchanged = invoke("current_profile", json!({})).unwrap();
    assert_eq!(unchanged["canUndo"], false);
    assert_eq!(unchanged["bindings"], json!([]));
    back["outputs"] = json!(["layer:0:switch"]);
    let saved = invoke(
        "set_binding",
        json!({"expected":token,"binding":binding,"back":back}),
    )
    .unwrap();
    assert_eq!(saved["bindings"].as_array().unwrap().len(), 2);
    assert!(invoke("set_binding", json!({"expected":token,"binding":binding})).is_err());
    assert_eq!(
        invoke("current_profile", json!({})).unwrap()["canUndo"],
        true
    );
    use tauri::Manager;
    let core = app.state::<Core>();
    let undone = step(&core, &serde_json::from_value(saved).unwrap(), true).unwrap();
    assert!(undone.bindings.is_empty() && !undone.can_undo && undone.can_redo);
    let token = json!({"id": undone.id, "revision": undone.revision});
    let menu = json!({
        "name":"Tools","activation":"button.left_shoulder","stick":"right",
        "sectors":[{"label":"A","outputs":["key:KeyA"]},{"label":"B","outputs":["wheel:down"]}]
    });
    assert!(invoke("set_radial", json!({"expected":token,"menus":[menu,menu]})).is_err());
    let saved = invoke("set_radial", json!({"expected":token,"menus":[menu]})).unwrap();
    assert_eq!(saved["radial"], json!([menu]));
    assert!(invoke("set_radial", json!({"expected":token,"menus":[]})).is_err());
    assert_eq!(core.store.load(&undone.id).unwrap().0.radial.len(), 1);
    let reverted = step(&core, &serde_json::from_value(saved).unwrap(), true).unwrap();
    assert!(reverted.radial.is_empty());
}

#[test]
fn restore_checks_revision_supports_undo_and_recovers_deleted_profiles() {
    let (_temp, core) = fixture();
    let a = create(&core, "Alpha");
    let changed = edit(&core, &expected(&a), |m| {
        m.name = "Beta".into();
        Ok(())
    })
    .unwrap();
    let stamp = core.store.backups().unwrap()[0].stamp;
    assert!(commands::restore(&core, &a.id, stamp, Some(&expected(&a))).is_err());
    let restored = commands::restore(&core, &a.id, stamp, Some(&expected(&changed))).unwrap();
    assert_eq!(restored.name, "Alpha");
    assert_eq!(
        step(&core, &expected(&restored), true).unwrap().name,
        "Beta"
    );
    let b = create(&core, "Other");
    assert!(commands::restore(&core, &a.id, stamp, Some(&expected(&b))).is_err());
    core.store.delete(&a.id).unwrap();
    let copy = commands::restore(&core, &a.id, stamp, None).unwrap();
    assert_ne!(copy.id, a.id);
    assert!(copy.name.starts_with("Alpha"));
    assert_eq!(core.store.load(&b.id).unwrap().0.name, "Other");
}

#[test]
fn trigger_slots_can_be_edited_and_removed_independently_across_reloads() {
    let (_dir, core) = fixture();
    let mut p = create(&core, "Ranges");
    let binding = |slot, min, max, outputs: Vec<&str>| -> BindingInput {
        serde_json::from_value(json!({
            "control":"trigger.right", "trigger":"axis", "options":{ "slot":slot, "min":min, "max":max, "cycle":true, "delay":350 },
            "toggle":false, "layer":0, "outputs":outputs
        })).unwrap()
    };
    for b in [
        binding(0, 0, 50, vec!["key:KeyA"]),
        binding(1, 50, 100, vec!["key:KeyB"]),
        binding(1, 60, 100, vec!["key:KeyC"]),
    ] {
        p = edit(&core, &expected(&p), |m| commands::apply_pair(m, &b, None)).unwrap();
    }
    p = core.open(&p.id).unwrap();
    assert_eq!(p.bindings.len(), 2);
    assert_eq!(p.bindings[1].options.min, Some(60));
    assert_eq!(p.bindings[1].options.delay, Some(350));
    let mut bad = binding(0, 0, 50, vec!["key:KeyA"]);
    bad.control = "button.south".into();
    assert!(
        edit(&core, &expected(&p), |m| commands::apply_pair(
            m, &bad, None
        ))
        .is_err()
    );
    let erase = binding(0, 0, 50, vec![]);
    let changed = edit(&core, &expected(&p), |m| {
        commands::apply_pair(m, &erase, None)
    })
    .unwrap();
    assert_eq!(changed.bindings.len(), 1);
    assert_eq!(changed.bindings[0].outputs[0].id, "key:KeyC");
}
