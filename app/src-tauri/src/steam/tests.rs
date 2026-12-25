use super::*;
use std::fs;

fn game(root: &Path, id: u32, dir: &str) -> PathBuf {
    let path = root.join("steamapps").join("common").join(dir);
    fs::create_dir_all(&path).unwrap();
    fs::write(root.join(format!("steamapps/appmanifest_{id}.acf")),
        format!(r#""AppState" {{ "appid" "{id}" "name" "Game {id}" "StateFlags" "4" "installdir" "{dir}" }}"#)).unwrap();
    path
}

#[test]
fn detects_libraries_with_legacy_and_current_paths_and_only_matching_executables() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("Steam");
    let other = temp.path().join("More Games");
    let legacy = temp.path().join("Older");
    game(&root, 101, "One");
    let dir = game(&other, 202, "Two");
    game(&legacy, 303, "Drei");
    let path = |p: &Path| p.to_string_lossy().replace('\\', r"\\");
    fs::write(root.join("steamapps/libraryfolders.vdf"),
        format!(r#""LibraryFolders" {{ "1" {{ "path" "{}" "apps" {{ "202" "0" }} }} "2" "{}" "3" "{}" }}"#,
             path(&other),path(&legacy),path(&other))).unwrap();
    let found = library::scan(&root);
    assert!(!found.incomplete);
    assert_eq!(found.games.len(), 3);
    let links = [("202".into(), "Pad".into())].into();
    let probe = |p: &Path| library::foreground(&root, p, &links);
    assert_eq!(probe(&dir.join("bin/win64/game.exe")), Some(202));
    assert_eq!(
        probe(&dir.with_file_name("Two Extra").join("game.exe")),
        None
    );
    assert_eq!(probe(&root.join("steamapps/common/Two/game.exe")), None);
    assert_eq!(probe(&dir.join("../Else/game.exe")), None);
    assert_eq!(probe(&root.join("steam.exe")), None);
    assert_eq!(
        probe(&temp.path().join("Unknown/steamapps/common/Two/game.exe")),
        None
    );
    fs::remove_file(other.join("steamapps/appmanifest_202.acf")).unwrap();
    assert_eq!(probe(&dir.join("bin/win64/game.exe")), None);
}

#[test]
fn skips_partial_or_invalid_manifests_and_handles_malformed_vdf() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    game(root, 101, "One");
    let apps = root.join("steamapps");
    fs::write(
        apps.join("libraryfolders.vdf"),
        r#""libraryfolders" { "0" { "#,
    )
    .unwrap();
    for (id, folder, state) in [
        (202, "One", 2),
        (303, "..", 4),
        (404, "One", 4),
        (505, "Missing", 4),
    ] {
        let internal = if id == 404 { 101 } else { id };
        fs::write(apps.join(format!("appmanifest_{id}.acf")),
            format!(r#""AppState" {{ "appid" "{internal}" "name" "Bad" "StateFlags" "{state}" "installdir" "{folder}" }}"#)).unwrap();
    }
    let scan = library::scan(root);
    assert!(scan.incomplete);
    assert_eq!(scan.games.len(), 1);
    let input = "\u{feff}// test\n\"Game\" { \"Name\" \"Escaped \\\"title\\\"\" }";
    assert_eq!(
        vdf::parse(input)
            .unwrap()
            .child("game")
            .unwrap()
            .get("NAME"),
        Some("Escaped \"title\"")
    );
    assert!(vdf::parse(&r#""x" {"#.repeat(1024)).is_none());
}

#[test]
fn finds_local_art_in_hashed_and_flat_caches_without_publishing_paths() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    game(root, 101, "One");
    game(root, 202, "Two");
    let cache = root.join("appcache/librarycache");
    let hash = "a".repeat(40);
    let folder = cache.join("101").join(&hash);
    fs::create_dir_all(&folder).unwrap();
    let cover = folder.join("library_capsule.jpg");
    let icon = cache.join("101").join(format!("{hash}.jpg"));
    for f in [&cover, &icon, &cache.join("202_library_600x900.jpg")] {
        fs::write(f, b"\xff\xd8\xfftest").unwrap();
    }
    let catalog = Catalog::default();
    let mut settings = Settings::default();
    settings.steam_profiles.insert("101".into(), "one".into());
    let saved: Settings = toml::from_str(&toml::to_string(&settings).unwrap()).unwrap();
    let warnings = discover(Some(root.into()), &catalog);
    let library = view(&catalog, &saved, warnings);
    assert_eq!(library.games[0].profile.as_deref(), Some("one"));
    assert!(library.games[0].cover && library.games[0].icon);
    assert!(library.games[1].cover && !library.games[1].icon);
    assert!(!serde_json::to_string(&library).unwrap().contains(&hash));
    assert!(images::read(&cache, &cover).is_some());
    assert!(images::read(&folder, &icon).is_none());
    fs::write(&icon, b"<svg></svg>").unwrap();
    assert!(images::read(&cache, &icon).is_none());
    assert!(check(&catalog, 404).is_err());
    fs::remove_file(root.join("steamapps/appmanifest_101.acf")).unwrap();
    assert!(check(&catalog, 101).is_err());
    assert!(!discover(None, &catalog).is_empty());
    assert!(view(&catalog, &saved, vec![]).games.is_empty());
}
