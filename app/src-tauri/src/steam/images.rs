use serde::Deserialize;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Kind {
    Cover,
    Icon,
}

#[derive(Default)]
pub(super) struct Images {
    pub cover: Option<PathBuf>,
    pub icon: Option<PathBuf>,
}

fn hashed(s: &str) -> bool {
    (32..=64).contains(&s.len()) && s.bytes().all(|c| c.is_ascii_hexdigit())
}

impl Images {
    pub fn discover(cache: &Path, id: u32) -> Self {
        let path = cache.join(id.to_string());
        let mut candidates = Vec::new();
        let mut list = |dir: &Path, nested: bool| {
            let mut hashes = Vec::new();
            for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                if nested && hashed(&name) {
                    if entry.file_type().is_ok_and(|t| t.is_dir()) {
                        hashes.push(entry.path());
                    }
                } else {
                    candidates.push((name, entry.path()));
                }
            }
            hashes
        };
        for sub in list(&path, true) {
            list(&sub, false);
        }
        let mut cover = None;
        let mut icon = None;
        let mut rank = usize::MAX;
        const COVERS: [&str; 5] = [
            "library_capsule",
            "library_600x900",
            "library_header",
            "header",
            "library_hero",
        ];
        for base in COVERS.into_iter().chain(["icon"]) {
            let old = cache.join(format!("{id}_{base}.jpg"));
            if old.is_file() {
                candidates.push((format!("{base}.jpg"), old));
            }
        }
        let legacy_icon = cache.join(format!("{id}_icon.ico"));
        if legacy_icon.is_file() {
            candidates.push(("icon.ico".into(), legacy_icon));
        }
        for (name, file) in candidates {
            let Some((stem, ext)) = name.rsplit_once('.') else {
                continue;
            };
            if !matches!(ext, "jpg" | "png" | "webp" | "jpeg" | "ico") {
                continue;
            }
            if hashed(stem) || stem == "icon" || stem == "clienticon" {
                icon = Some(file);
            } else if let Some(priority) = COVERS.iter().position(|v| {
                stem == *v
                    || stem
                        .strip_prefix(v)
                        .is_some_and(|s| s.starts_with("_2x") || s.starts_with("_english"))
            }) && priority < rank
            {
                cover = Some(file);
                rank = priority;
            }
        }
        Self { cover, icon }
    }
}

pub(super) fn read(cache: &Path, file: &Path) -> Option<Vec<u8>> {
    const LIMIT: u64 = 4 * 1024 * 1024;
    let canonical = file.canonicalize().ok()?;
    if !canonical.starts_with(cache.canonicalize().ok()?) {
        return None;
    }
    let mut bytes = Vec::new();
    fs::File::open(canonical)
        .ok()?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.len() as u64 > LIMIT {
        return None;
    }
    let valid = bytes.starts_with(b"\xff\xd8\xff")
        || bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        || bytes.starts_with(b"\0\0\x01\0")
        || (bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP"));
    valid.then_some(bytes)
}
