// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The store listing's inputs: the device frames and the captures the
//! render composes, kept in the `releases` bucket rather than in history.
//! Each input tree under `distribution/fastlane/` mirrors one prefix:
//! `res/<path>` is `assets/frames/<path>`, and `captures/<path>` is
//! `assets/captures/<path>`. Every release run fetches what the render
//! reads; only a person's upload writes them.

use crate::releases::distributables;
use anyhow::{Context as _, Result, bail};
use opendal::{ErrorKind, Operator};
use std::{
    fs,
    path::{Path, PathBuf},
};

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
        for (path, relative) in distributables::matching(root, &format!("{tree}**/*.png"))? {
            let key = key_for(&relative).expect("a path under an input tree has a key");
            candidates.push((path, key));
        }
    }
    candidates.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(candidates)
}

/// Downloads what a fetch takes from `client` into the fastlane directory at
/// `root`, replacing what is there, and returns the keys fetched. Fails when
/// the frames prefix holds no frame; a single missing frame or capture is
/// left to the render, which names it.
pub async fn fetch(client: &Operator, root: &Path) -> Result<Vec<String>> {
    let mut keys = Vec::new();
    for entry in client
        .list(FRAMES_PREFIX)
        .await
        .with_context(|| format!("listing {FRAMES_PREFIX}"))?
    {
        keys.push(entry.path().to_owned());
    }
    for entry in client
        .list_with(CAPTURES_PREFIX)
        .recursive(true)
        .await
        .with_context(|| format!("listing {CAPTURES_PREFIX}"))?
    {
        keys.push(entry.path().to_owned());
    }
    keys.retain(|key| fetched(key));
    keys.sort();
    if !keys.iter().any(|key| key.starts_with(FRAMES_PREFIX)) {
        bail!("no frame under {FRAMES_PREFIX}; upload them with `just tauri::upload-assets`");
    }

    for key in &keys {
        let path = root.join(path_for(key).expect("a fetched key sits under an input prefix"));
        let bytes = client
            .read(key)
            .await
            .with_context(|| format!("reading {key}"))?
            .to_vec();
        let parent = path.parent().expect("a fetched path has a parent");
        fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
        fs::write(&path, bytes).with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(keys)
}

/// What an upload did with one file.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Written,
    /// The store already held the key, and the upload was not told to
    /// replace it.
    Kept,
}

/// Writes `bytes` to `key`, keeping an object already there unless
/// `replace`. `If-None-Match: *` makes the keep atomic, as for releases.
pub async fn upload(
    client: &Operator,
    key: &str,
    bytes: Vec<u8>,
    replace: bool,
) -> Result<Outcome> {
    let written = if replace {
        client.write(key, bytes).await
    } else {
        client.write_with(key, bytes).if_not_exists(true).await
    };
    match written {
        Ok(_) => Ok(Outcome::Written),
        Err(error) if error.kind() == ErrorKind::ConditionNotMatch => Ok(Outcome::Kept),
        Err(error) => Err(error).with_context(|| format!("uploading to {key}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn memory() -> Operator {
        Operator::new(opendal::services::Memory::default()).unwrap()
    }

    fn block_on<F: std::future::Future>(future: F) -> F::Output {
        tokio::runtime::Runtime::new().unwrap().block_on(future)
    }

    /// A fetch writes the keyed frames and every capture where the render
    /// reads them, and nothing from `exports/`.
    #[test]
    fn a_fetch_writes_what_the_render_reads_where_it_reads_it() {
        let store = memory();
        let root = tempfile::tempdir().unwrap();
        let keys = block_on(async {
            for key in [
                "assets/frames/apple-iphone-17-pro.png",
                "assets/frames/exports/backdrop.png",
                "assets/frames/exports/apple-iphone-17-pro/silver.png",
                "assets/captures/ios/en-US/library.png",
                "assets/captures/android/en-US/library.png",
            ] {
                store.write(key, key.as_bytes().to_vec()).await.unwrap();
            }
            fetch(&store, root.path()).await.unwrap()
        });

        assert_eq!(
            keys,
            [
                "assets/captures/android/en-US/library.png",
                "assets/captures/ios/en-US/library.png",
                "assets/frames/apple-iphone-17-pro.png",
            ]
        );
        for key in &keys {
            let path = root.path().join(path_for(key).unwrap());
            assert_eq!(fs::read_to_string(path).unwrap(), *key);
        }
        assert!(!root.path().join("res/exports").exists());
    }

    #[test]
    fn a_fetch_with_no_frame_names_the_upload() {
        let store = memory();
        let root = tempfile::tempdir().unwrap();
        let error = block_on(async {
            for key in [
                "assets/frames/exports/backdrop.png",
                "assets/captures/ios/en-US/library.png",
            ] {
                store.write(key, vec![0]).await.unwrap();
            }
            fetch(&store, root.path()).await.unwrap_err()
        });
        let message = error.to_string();
        assert!(
            message.contains(FRAMES_PREFIX) && message.contains("just tauri::upload-assets"),
            "{message}"
        );
    }

    #[test]
    fn an_upload_keeps_an_existing_object_unless_told_to_replace_it() {
        let store = memory();
        let key = "assets/captures/ios/en-US/library.png";
        block_on(async {
            let first = upload(&store, key, b"first".to_vec(), false).await;
            assert_eq!(first.unwrap(), Outcome::Written);
            let again = upload(&store, key, b"second".to_vec(), false).await;
            assert_eq!(again.unwrap(), Outcome::Kept);
            assert_eq!(store.read(key).await.unwrap().to_vec(), b"first");

            let replaced = upload(&store, key, b"third".to_vec(), true).await;
            assert_eq!(replaced.unwrap(), Outcome::Written);
            assert_eq!(store.read(key).await.unwrap().to_vec(), b"third");
        });
    }
}
