use crate::digest::sha256_hex;
use reqwest::blocking::Client;
use semver::Version;
use serde::{Deserialize, Serialize};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const REPO: &str = "repos/Atrixo/yPadder/releases";
const LIMIT: u64 = 128 << 20;
const WAIT: Duration = Duration::from_secs(120);

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    body: Option<String>,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    id: u64,
    size: u64,
    state: String,
    digest: Option<String>,
}

#[derive(Serialize, Debug, Clone)]
pub(crate) struct Offer {
    pub version: String,
    pub notes: Option<String>,
    pub size: u64,
    pub portable: bool,
    #[serde(skip)]
    id: u64,
    #[serde(skip)]
    digest: String,
}

#[derive(Debug, PartialEq)]
pub(super) enum Error {
    Fetch,
    Authentication,
    Invalid,
    Storage,
    Start,
    Changed,
    Busy,
}

type Result<T> = std::result::Result<T, Error>;

fn private_request(route: &str, accept: &str, max: u64) -> Result<Vec<u8>> {
    let path = std::env::var_os("ProgramFiles")
        .map(PathBuf::from)
        .ok_or(Error::Authentication)?
        .join("GitHub CLI/gh.exe");
    let mut tmp = tempfile::tempfile().map_err(|_| Error::Storage)?;
    let writer = tmp.try_clone().map_err(|_| Error::Storage)?;
    let mut command = Command::new(path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut process = command
        .args([
            "api",
            "--hostname",
            "github.com",
            "-H",
            &format!("Accept: {accept}"),
            route,
        ])
        .env("GH_PROMPT_DISABLED", "1")
        .stdin(Stdio::null())
        .stdout(writer)
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| Error::Authentication)?;
    let started = Instant::now();
    loop {
        if let Some(status) = process.try_wait().map_err(|_| Error::Fetch)? {
            if !status.success() {
                return Err(Error::Authentication);
            }
            break;
        }
        if started.elapsed() > WAIT || tmp.metadata().is_ok_and(|m| m.len() > max) {
            let _ = process.kill();
            let _ = process.wait();
            return Err(Error::Fetch);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    tmp.rewind().map_err(|_| Error::Storage)?;
    bounded(tmp, max)
}

fn bounded(source: impl Read, max: u64) -> Result<Vec<u8>> {
    let mut bytes = vec![];
    source
        .take(max + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Error::Fetch)?;
    if bytes.len() as u64 > max {
        return Err(Error::Invalid);
    }
    Ok(bytes)
}

fn request(suffix: &str, auth: bool, max: u64) -> Result<Vec<u8>> {
    let route = format!("{REPO}/{suffix}");
    let accept = if suffix == "latest" {
        "application/vnd.github+json"
    } else {
        "application/octet-stream"
    };
    github(&route, accept, auth, max)
}

pub(super) fn catalog(auth: bool) -> Result<String> {
    let bytes = github(
        "repos/Atrixo/yPadder/contents/library/games.json?ref=main",
        "application/vnd.github.raw+json",
        auth,
        1 << 20,
    )?;
    String::from_utf8(bytes).map_err(|_| Error::Invalid)
}

fn github(route: &str, accept: &str, auth: bool, max: u64) -> Result<Vec<u8>> {
    if auth {
        return private_request(route, accept, max);
    }
    let client = Client::builder()
        .https_only(true)
        .user_agent("yPadder updater")
        .timeout(WAIT)
        .connect_timeout(Duration::from_secs(12))
        .build()
        .map_err(|_| Error::Fetch)?;
    let response = client
        .get(format!("https://api.github.com/{route}"))
        .header("Accept", accept)
        .send()
        .map_err(|_| Error::Fetch)?;
    if response.status().as_u16() == 404 {
        return Err(Error::Authentication);
    }
    if !response.status().is_success() {
        return Err(Error::Fetch);
    }
    bounded(response, max)
}

fn release_notes(body: &str) -> Option<String> {
    let mut chars = body.trim().chars().filter(|c| {
        !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
            && (!c.is_control() || matches!(c, '\n' | '\t'))
    });
    let mut notes: String = chars.by_ref().take(8192).collect();
    if chars.next().is_some() {
        notes.push('…');
    }
    (!notes.is_empty()).then_some(notes)
}

fn choose(release: Release, current: &str, portable: bool) -> Result<Option<Offer>> {
    let raw = release.tag_name.strip_prefix('v').ok_or(Error::Invalid)?;
    let version = Version::parse(raw).map_err(|_| Error::Invalid)?;
    if release.draft || release.prerelease || !version.pre.is_empty() || !version.build.is_empty() {
        return Err(Error::Invalid);
    }
    if version <= Version::parse(current).map_err(|_| Error::Invalid)? {
        return Ok(None);
    }
    let end = if portable {
        "portable.zip"
    } else {
        "setup.exe"
    };
    let expected = format!("yPadder_{version}_x64-{end}");
    let mut assets = release.assets.into_iter().filter(|a| a.name == expected);
    let asset = assets.next().ok_or(Error::Invalid)?;
    if assets.next().is_some()
        || asset.state != "uploaded"
        || asset.id == 0
        || !(1..=LIMIT).contains(&asset.size)
    {
        return Err(Error::Invalid);
    }
    let digest = asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .ok_or(Error::Invalid)?;
    if digest.len() != 64 || !digest.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(Error::Invalid);
    }
    Ok(Some(Offer {
        version: raw.into(),
        notes: release.body.as_deref().and_then(release_notes),
        portable,
        size: asset.size,
        id: asset.id,
        digest: digest.to_ascii_lowercase(),
    }))
}

pub(super) fn latest(auth: bool, portable: bool, current: &str) -> Result<Option<Offer>> {
    let data = request("latest", auth, 2 << 20)?;
    choose(
        serde_json::from_slice(&data).map_err(|_| Error::Invalid)?,
        current,
        portable,
    )
}

fn unpack(data: Vec<u8>, offer: &Offer) -> Result<Vec<u8>> {
    if data.len() as u64 != offer.size || sha256_hex(&data) != offer.digest {
        return Err(Error::Invalid);
    }
    let exe = if offer.portable {
        let mut zip =
            zip::ZipArchive::new(std::io::Cursor::new(data)).map_err(|_| Error::Invalid)?;
        bounded(
            zip.by_name("yPadder.exe").map_err(|_| Error::Invalid)?,
            LIMIT,
        )?
    } else {
        data
    };
    if !exe.starts_with(b"MZ") {
        return Err(Error::Invalid);
    }
    Ok(exe)
}

pub(super) fn download(offer: &Offer, auth: bool) -> Result<Vec<u8>> {
    unpack(
        request(&format!("assets/{}", offer.id), auth, offer.size)?,
        offer,
    )
}

fn stage(dir: &Path, exe: &[u8]) -> Result<tempfile::NamedTempFile> {
    let mut staged = tempfile::Builder::new()
        .prefix("yPadder-")
        .suffix(".exe")
        .tempfile_in(dir)
        .map_err(|_| Error::Storage)?;
    staged
        .write_all(exe)
        .and_then(|_| staged.as_file().sync_all())
        .map_err(|_| Error::Storage)?;
    Ok(staged)
}

fn replace(exe_path: &Path, exe: &[u8]) -> Result<()> {
    let dir = exe_path.parent().ok_or(Error::Storage)?;
    let staged = stage(dir, exe)?;
    let backup = dir.join("Data").join("previous.exe");
    std::fs::create_dir_all(backup.parent().ok_or(Error::Storage)?).map_err(|_| Error::Storage)?;
    std::fs::rename(exe_path, &backup).map_err(|_| Error::Storage)?;
    if staged.persist_noclobber(exe_path).is_err() {
        let _ = std::fs::rename(backup, exe_path);
        return Err(Error::Storage);
    }
    Ok(())
}

pub(super) fn install(offer: &Offer, exe: &[u8]) -> Result<()> {
    if offer.portable {
        return replace(&std::env::current_exe().map_err(|_| Error::Storage)?, exe);
    }
    let dir = tempfile::Builder::new()
        .prefix("yPadder-")
        .tempdir()
        .map_err(|_| Error::Storage)?;
    let path = dir.path().join("setup.exe");
    stage(dir.path(), exe)?
        .persist_noclobber(&path)
        .map_err(|_| Error::Storage)?;
    Command::new(path)
        .current_dir(dir.path())
        .spawn()
        .map_err(|_| Error::Start)?;
    let _ = dir.keep();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(data: &[u8]) -> Release {
        Release {
            tag_name: "v1.0.0".into(),
            body: None,
            draft: false,
            prerelease: false,
            assets: vec![Asset {
                name: "yPadder_1.0.0_x64-setup.exe".into(),
                id: 8,
                size: data.len() as u64,
                state: "uploaded".into(),
                digest: Some(format!("sha256:{}", sha256_hex(data))),
            }],
        }
    }

    #[test]
    fn optional_release_notes_are_bounded_plain_text() {
        let mut r = release(b"MZtest");
        r.body = Some(" Unicode ✔\r\n\u{202e}<b>text</b> ".into());
        let offer = choose(r, "0.5.0", false).unwrap().unwrap();
        assert_eq!(offer.notes.as_deref(), Some("Unicode ✔\n<b>text</b>"));
        assert_eq!(release_notes("  \r\n  "), None);
        let long = release_notes(&"✔".repeat(8193)).unwrap();
        assert_eq!(long.chars().count(), 8193);
        assert!(long.ends_with('…'));
    }

    #[test]
    fn only_a_newer_stable_matching_package_is_offered() {
        let data = b"MZtest";
        assert!(choose(release(data), "1.0.0", false).unwrap().is_none());
        assert!(choose(release(data), "1.0.1", false).unwrap().is_none());
        assert!(choose(release(data), "0.5.0", true).is_err());
        let mut r = release(data);
        r.draft = true;
        assert!(choose(r, "0.6.0", false).is_err());
        let mut r = release(data);
        r.tag_name = "v1.0.0-beta.1".into();
        assert!(choose(r, "0.6.0", false).is_err());
        let mut r = release(data);
        r.assets[0].digest = None;
        assert!(choose(r, "0.6.0", false).is_err());
    }

    #[test]
    fn verifies_an_uppercase_release_digest_with_leading_zeroes() {
        let data = b"MZtest575";
        let mut r = release(data);
        r.assets[0].digest =
            Some("sha256:000A46C1D9769AB982179531BA997E3440D37A8B0679D048E8FA91944C4C1228".into());
        let offer = choose(r, "0.6.0", false).unwrap().unwrap();
        assert_eq!(unpack(data.to_vec(), &offer).unwrap(), data);
    }

    #[test]
    fn rejects_changed_payload_or_wrong_size() {
        let data = b"MZtest";
        let offer = choose(release(data), "0.6.0", false).unwrap().unwrap();
        assert_eq!(unpack(data.to_vec(), &offer).unwrap(), data);
        assert!(unpack(b"MZedit".to_vec(), &offer).is_err());
        assert!(unpack(b"MZ".to_vec(), &offer).is_err());
        assert!(bounded(&data[..], 5).is_err());
    }

    #[test]
    fn portable_swap_retains_previous_binary_and_profile_data() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("Data");
        std::fs::create_dir(&data).unwrap();
        let profile = data.join("settings.toml");
        std::fs::write(&profile, b"example").unwrap();
        let exe = dir.path().join("yPadder.exe");
        std::fs::write(&exe, b"MZold").unwrap();
        let mut archive = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, bytes) in [("yPadder.exe", "MZnew"), ("Data/settings.toml", "bad")] {
            archive
                .start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            archive.write_all(bytes.as_bytes()).unwrap();
        }
        let bytes = archive.finish().unwrap().into_inner();
        let mut r = release(&bytes);
        r.assets[0].name = "yPadder_1.0.0_x64-portable.zip".into();
        let offer = choose(r, "0.6.0", true).unwrap().unwrap();
        replace(&exe, &unpack(bytes, &offer).unwrap()).unwrap();
        assert_eq!(std::fs::read(exe).unwrap(), b"MZnew");
        assert_eq!(std::fs::read(data.join("previous.exe")).unwrap(), b"MZold");
        assert_eq!(std::fs::read(profile).unwrap(), b"example");
    }
}
