// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Uploads the renamed distributables and the staged listing to the
//! `releases` bucket through the shared client in [`xtask::releases::store`],
//! or, on a dry run, names what it would write and copies the listing out.
//! The channel is derived from the tag's version rather than accepted as an
//! argument, and every staged file is checked against the keys the scheme
//! produces (see [`xtask::releases::distributables`]) before any credential
//! is derived.

use anyhow::{Context as _, Result};
use clap::Parser;
use std::{fs, path::PathBuf};
use xtask::{
    releases::version::Version,
    releases::{distributables, store},
};

#[derive(Parser)]
pub struct Options {
    /// The directory every build's `release distributables rename` output
    /// merges into; each file is uploaded to the key its name and extension
    /// determine, and each under `listing/` beneath the release's listing
    /// prefix.
    #[arg(long)]
    from: PathBuf,

    /// The release tag, e.g. `v0.1.1` or `v0.2.0-nightly.20261019`. Both
    /// the store's version segment and the saved filename come from this
    /// exactly; the channel and series are derived from it, never supplied.
    #[arg(long)]
    tag: String,

    /// How long the derived store credential stays valid, in seconds.
    #[arg(long, default_value_t = store::DEFAULT_TTL_SECONDS)]
    ttl_seconds: u64,

    /// Write `upload.txt`, naming every key the upload would write, and a
    /// copy of the staged listing under `--into` instead of uploading. No
    /// store client is built, so no credential is derived.
    #[arg(long, requires = "into")]
    dry_run: bool,

    /// The directory a dry run writes under.
    #[arg(long, requires = "dry_run")]
    into: Option<PathBuf>,
}

pub fn run(args: Options) -> Result<()> {
    let channel = args.tag.parse::<Version>()?.channel();
    let files = distributables::staged_files(&args.from, channel, &args.tag)?;

    if args.dry_run {
        let dir = args.into.context("`--dry-run` needs `--into`")?;
        let mut keys = String::new();
        for (path, key) in &files {
            if let Ok(relative) = path.strip_prefix(args.from.join(distributables::LISTING)) {
                let copy = dir.join(distributables::LISTING).join(relative);
                let parent = copy.parent().expect("a listing file has a parent");
                fs::create_dir_all(parent)
                    .with_context(|| format!("creating {}", parent.display()))?;
                fs::copy(path, &copy)
                    .with_context(|| format!("copying {} to {}", path.display(), copy.display()))?;
            }
            keys.push_str(key);
            keys.push('\n');
        }
        let list = dir.join("upload.txt");
        fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
        fs::write(&list, keys).with_context(|| format!("writing {}", list.display()))?;
        println!(
            "dry run: {} names {} key(s) for {}",
            list.display(),
            files.len(),
            args.tag
        );
        return Ok(());
    }

    let client = store::create_r2_client(store::Grant::Channel(channel), args.ttl_seconds)?;

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("failed to build tokio runtime")?;

    for (path, key) in files {
        let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        runtime.block_on(store::upload(&client, &key, bytes))?;
        println!("uploaded {} to {key}", path.display());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn write(root: &Path, relative: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, relative).unwrap();
    }

    /// Runs with no credential to resolve, so a client built along the way
    /// would fail it.
    #[test]
    fn a_dry_run_names_every_key_and_copies_out_the_listing() {
        let dir = tempfile::tempdir().unwrap();
        let tag = "v0.1.0-pre.2";
        let staged = dir.path().join("release");
        let listing = [
            "en-US.html",
            "metadata/android/en-US/images/phoneScreenshots/01-overview.png",
            "metadata/ios/screenshots/en-US/01-overview.png",
        ];
        write(&staged, "waypoints-v0.1.0-pre.2.dmg");
        write(&staged, "waypoints-v0.1.0-pre.2.aab");
        for file in listing {
            write(&staged, &format!("listing/{file}"));
        }

        let into = dir.path().join("dry-run");
        run(Options {
            from: staged,
            tag: tag.to_owned(),
            ttl_seconds: store::DEFAULT_TTL_SECONDS,
            dry_run: true,
            into: Some(into.clone()),
        })
        .unwrap();

        let keys = fs::read_to_string(into.join("upload.txt")).unwrap();
        assert_eq!(
            keys.lines().collect::<Vec<_>>(),
            [
                "preview/v0.1.x/android/arm64/waypoints-v0.1.0-pre.2.aab",
                "preview/v0.1.x/macos/arm64/waypoints-v0.1.0-pre.2.dmg",
                "preview/v0.1.x/listing/v0.1.0-pre.2/en-US.html",
                "preview/v0.1.x/listing/v0.1.0-pre.2/metadata/android/en-US/images/phoneScreenshots/01-overview.png",
                "preview/v0.1.x/listing/v0.1.0-pre.2/metadata/ios/screenshots/en-US/01-overview.png",
            ]
        );

        let mut copied = Vec::new();
        for entry in walk(&into.join("listing")) {
            copied.push(
                entry
                    .strip_prefix(into.join("listing"))
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
            );
        }
        copied.sort();
        assert_eq!(copied, listing);
    }

    fn walk(dir: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                files.extend(walk(&path));
            } else {
                files.push(path);
            }
        }
        files
    }
}
