// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The store listing's inputs: the device frames and the captures the
//! render composes, kept in the `releases` bucket rather than in history.
//! Each input tree under `src-tauri/fastlane/` mirrors one prefix:
//! `res/<path>` is `assets/frames/<path>`, and `captures/<path>` is
//! `assets/captures/<path>`. Every release run fetches what the render
//! reads; only a person's upload writes them.

use anyhow::{Context as _, Result};
use std::path::{Path, PathBuf};

/// The device frames: keyed frames at the top, their sources beneath
/// `exports/`.
pub const FRAMES_PREFIX: &str = "assets/frames/";

/// The captures, by platform, locale, and screen.
pub const CAPTURES_PREFIX: &str = "assets/captures/";

/// Every prefix the listing's inputs live under.
pub const PREFIXES: [&str; 2] = [FRAMES_PREFIX, CAPTURES_PREFIX];

/// Each input tree, relative to the fastlane directory, and the prefix it
/// mirrors.
const TREES: [(&str, &str); 2] = [("res/", FRAMES_PREFIX), ("captures/", CAPTURES_PREFIX)];

/// The key `path` is stored under, for a path relative to the fastlane
/// directory; `None` outside the two input trees.
pub fn key_for(path: &str) -> Option<String> {
    TREES.iter().find_map(|(tree, prefix)| {
        path.strip_prefix(tree)
            .filter(|rest| !rest.is_empty())
            .map(|rest| format!("{prefix}{rest}"))
    })
}

/// The path, relative to the fastlane directory, a stored `key` is fetched
/// to; `None` outside the two prefixes.
pub fn path_for(key: &str) -> Option<String> {
    TREES.iter().find_map(|(tree, prefix)| {
        key.strip_prefix(prefix)
            .filter(|rest| !rest.is_empty())
            .map(|rest| format!("{tree}{rest}"))
    })
}

/// Whether a fetch takes `key`: a PNG at the top of the frames prefix — a
/// keyed frame, never a source under `exports/` — or any PNG under the
/// captures prefix. Exactly what the render reads.
pub fn fetched(key: &str) -> bool {
    if !key.ends_with(".png") {
        return false;
    }
    if let Some(frame) = key.strip_prefix(FRAMES_PREFIX) {
        return !frame.contains('/');
    }
    key.starts_with(CAPTURES_PREFIX)
}

/// What an upload takes from the fastlane directory at `root`: every PNG
/// under `res/` and `captures/`, as its path and the key it goes to, in
/// key order. The tracked `.gitkeep` and `alpha-key.nu` are not PNGs.
pub fn upload_candidates(root: &Path) -> Result<Vec<(PathBuf, String)>> {
    let mut candidates = Vec::new();
    for (tree, _) in TREES {
        let pattern = root.join(tree).join("**").join("*.png");
        let pattern = pattern
            .to_str()
            .with_context(|| format!("{} is not UTF-8", pattern.display()))?;
        for path in glob::glob(pattern).with_context(|| format!("reading {pattern}"))? {
            let path = path.with_context(|| format!("walking {}", root.join(tree).display()))?;
            if !path.is_file() {
                continue;
            }
            let relative = path
                .strip_prefix(root)
                .expect("a glob under the root yields paths under it")
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            let key = key_for(&relative).expect("a path under an input tree has a key");
            candidates.push((path, key));
        }
    }
    candidates.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(candidates)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn a_tree_path_maps_to_its_key_and_back() {
        for (path, key) in [
            (
                "res/exports/backdrop.png",
                "assets/frames/exports/backdrop.png",
            ),
            (
                "res/exports/apple-iphone-17-pro/silver.png",
                "assets/frames/exports/apple-iphone-17-pro/silver.png",
            ),
            (
                "res/apple-iphone-17-pro.png",
                "assets/frames/apple-iphone-17-pro.png",
            ),
            (
                "captures/ios/en-US/library.png",
                "assets/captures/ios/en-US/library.png",
            ),
        ] {
            assert_eq!(key_for(path).as_deref(), Some(key), "{path}");
            assert_eq!(path_for(key).as_deref(), Some(path), "{key}");
        }
        for path in [
            "metadata/ios/screenshots/en-US/01.png",
            "res",
            "res/",
            "resx/a.png",
        ] {
            assert_eq!(key_for(path), None, "{path}");
        }
        for key in [
            "nightly/v0.1.x/a.png",
            "assets/frames/",
            "assets/other/a.png",
        ] {
            assert_eq!(path_for(key), None, "{key}");
        }
    }

    /// A fetch takes the keyed frames and every capture, and never a
    /// source under `exports/`.
    #[test]
    fn a_fetch_takes_frames_and_captures_but_no_source() {
        for key in [
            "assets/frames/apple-iphone-17-pro.png",
            "assets/frames/google-pixel-10-pro.png",
            "assets/captures/ios/en-US/library.png",
            "assets/captures/android/en-US/library.png",
        ] {
            assert!(fetched(key), "{key}");
        }
        for key in [
            "assets/frames/exports/backdrop.png",
            "assets/frames/exports/apple-iphone-17-pro/silver.png",
            "assets/frames/notes.txt",
            "assets/frames/",
            "nightly/v0.1.x/listing/v0.1.0-nightly.20261211/en-US.html",
        ] {
            assert!(!fetched(key), "{key}");
        }
    }

    /// An upload takes every PNG under both trees, sources included, and
    /// nothing else the trees track.
    #[test]
    fn an_upload_takes_every_png_under_both_trees() {
        let root = tempfile::tempdir().unwrap();
        for path in [
            "res/.gitkeep",
            "res/alpha-key.nu",
            "res/apple-iphone-17-pro.png",
            "res/exports/backdrop.png",
            "res/exports/apple-iphone-17-pro/silver.png",
            "captures/ios/en-US/library.png",
            "metadata/ios/screenshots/en-US/01.png",
            "en-US.html",
        ] {
            let file = root.path().join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, path).unwrap();
        }

        let candidates = upload_candidates(root.path()).unwrap();
        let keys: Vec<&str> = candidates.iter().map(|(_, key)| key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "assets/captures/ios/en-US/library.png",
                "assets/frames/apple-iphone-17-pro.png",
                "assets/frames/exports/apple-iphone-17-pro/silver.png",
                "assets/frames/exports/backdrop.png",
            ]
        );
        for (path, key) in &candidates {
            assert_eq!(
                fs::read_to_string(path).unwrap(),
                path_for(key).unwrap(),
                "{key}"
            );
        }
    }
}
