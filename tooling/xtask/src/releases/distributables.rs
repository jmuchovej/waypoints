// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Where a build's artifacts go between the bundler and the store.
//!
//! Every build renames its published and updater artifacts out of the
//! bundler's nested output into the flat [`STAGE_DIR`], each as
//! `waypoints-{tag}.{ext}` — the name it is stored under — so the build
//! uploads one flat artifact and the publishing job only checks and writes
//! the merged directory. Every platform's extensions are its own, so the
//! extension alone files a staged name under its `{os}/{arch}`, and the
//! object key mirrors the design's layout exactly:
//! `{channel}/{series}/{os}/{arch}/waypoints-{tag}.{ext}`.
//!
//! The same key set serves the uploader (what a staged file may be), the
//! withdrawal (what a shortfall run could have written), and the stage (what
//! a build must have produced). One derivation, three readers.
//!
//! iOS also stages the [`APP_STORE_INFO`] its export wrote, beside the ipa:
//! TestFlight needs it there to upload off macOS, but it is upload metadata,
//! never a store object.
//!
//! The store listing `xfastlane prepare` rendered is staged too, as the one
//! subdirectory, `listing/`, and stored beneath [`listing_prefix`] at its
//! path under the fastlane directory. Only the PNGs under `metadata/` and
//! the top-level `<locale>.html` sheets may sit there: the frames and
//! captures the render reads are never a release's to publish.

use crate::{
    Channel, Platform, PublishedTarget,
    constants::{APP_STORE_INFO, FASTLANE_DIR, STAGE_DIR},
    releases::version::Version,
};
use anyhow::{Context as _, Result, bail};
use std::{
    collections::BTreeMap,
    path::{Component, Path, PathBuf},
};

/// Where `xcodebuild -exportArchive` writes it: beside the ipa.
const APP_STORE_INFO_GLOB: &str = "src-tauri/gen/apple/build/**/AppStoreInfo.plist";

/// What a published artifact is named, staged and stored alike.
pub fn file_name(tag: &str, extension: &str) -> String {
    format!("waypoints-{tag}.{extension}")
}

/// `{channel}/{series}/{os}/{arch}/waypoints-{tag}.{extension}`.
pub fn object_key(
    channel: Channel,
    series: &str,
    target: &PublishedTarget,
    tag: &str,
    extension: &str,
) -> String {
    format!(
        "{channel}/{series}/{os}/{arch}/{name}",
        channel = channel.flavor(),
        os = target.os,
        arch = target.arch,
        name = file_name(tag, extension),
    )
}

/// Every file name `channel`'s required targets publish for `tag` —
/// installers and updater artifacts both — mapped to its store key.
pub fn published_keys(channel: Channel, tag: &str) -> Result<BTreeMap<String, String>> {
    let series = tag.parse::<Version>()?.series();
    Ok(channel
        .required_targets()
        .iter()
        .flat_map(|platform| {
            let target = platform.published_target();
            let extensions = target
                .extensions
                .iter()
                .chain(platform.updater_extensions());
            extensions
                .map(|extension| {
                    (
                        file_name(tag, extension),
                        object_key(channel, &series, &target, tag, extension),
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect())
}

/// The stage's one subdirectory, and the key segment its files sit under.
pub const LISTING: &str = "listing";

/// `{channel}/{series}/listing/{tag}/`: where `tag`'s store listing is kept.
pub fn listing_prefix(channel: Channel, tag: &str) -> Result<String> {
    let series = tag.parse::<Version>()?.series();
    Ok(format!(
        "{channel}/{series}/{LISTING}/{tag}/",
        channel = channel.flavor()
    ))
}

/// Whether `path`, relative to the listing's root, belongs to the listing:
/// a PNG under `metadata/`, or a top-level contact sheet.
fn is_listing_file(path: &str) -> bool {
    (path.starts_with("metadata/") && path.ends_with(".png"))
        || (!path.contains('/') && path.ends_with(".html"))
}

/// Copies the listing rendered under the fastlane directory at `root` into
/// the stage's `listing/`, returning the paths written. Reads nothing under
/// `res/` or `captures/`.
pub fn stage_listing(root: &Path) -> Result<Vec<PathBuf>> {
    let fastlane = root.join(FASTLANE_DIR);
    let mut sources = matching(&fastlane, "metadata/**/*.png")?;
    sources.extend(matching(&fastlane, "*.html")?);
    if sources.is_empty() {
        bail!(
            "no listing rendered under {}: run `xfastlane prepare` first",
            fastlane.display()
        );
    }

    let staged = root.join(STAGE_DIR).join(LISTING);
    let mut written = Vec::new();
    for (source, relative) in sources {
        let destination = staged.join(&relative);
        let parent = destination.parent().expect("a staged file has a parent");
        std::fs::create_dir_all(parent)
            .with_context(|| format!("creating {}", parent.display()))?;
        std::fs::copy(&source, &destination).with_context(|| {
            format!("copying {} to {}", source.display(), destination.display())
        })?;
        written.push(destination);
    }
    written.sort();
    Ok(written)
}

/// Every file under `dir` matching `pattern`, with its path relative to
/// `dir`, `/`-separated, in that path's order.
pub(crate) fn matching(dir: &Path, pattern: &str) -> Result<Vec<(PathBuf, String)>> {
    let full = format!(
        "{}/{pattern}",
        glob::Pattern::escape(&dir.to_string_lossy())
    );
    // What glob yields has lost a leading `./`.
    let base = dir
        .components()
        .filter(|part| *part != Component::CurDir)
        .collect::<PathBuf>();
    let mut files = Vec::new();
    for path in glob::glob(&full).with_context(|| format!("`{full}` is not a valid glob"))? {
        let path = path.with_context(|| format!("walking {}", dir.display()))?;
        if !path.is_file() {
            continue;
        }
        let relative = path
            .strip_prefix(&base)
            .expect("a glob under a directory yields paths under it")
            .components()
            .map(|part| part.as_os_str().to_string_lossy())
            .collect::<Vec<_>>()
            .join("/");
        files.push((path, relative));
    }
    files.sort_by(|a, b| a.1.cmp(&b.1));
    Ok(files)
}

/// Pairs each of `platform`'s published and updater artifacts under `root`
/// with its extension.
pub fn built_files(platform: Platform, root: &Path) -> Result<Vec<(PathBuf, &'static str)>> {
    let target = platform.published_target();

    let globs = platform.published_globs();
    anyhow::ensure!(
        globs.len() == target.extensions.len(),
        "{platform}: {} globs but {} published extensions",
        globs.len(),
        target.extensions.len()
    );
    let updater_globs = platform.updater_globs();
    let updater_extensions = platform.updater_extensions();
    anyhow::ensure!(
        updater_globs.len() == updater_extensions.len(),
        "{platform}: {} updater globs but {} updater extensions",
        updater_globs.len(),
        updater_extensions.len()
    );

    globs
        .iter()
        .zip(target.extensions)
        .chain(updater_globs.iter().zip(updater_extensions))
        .map(|(glob, extension)| Ok((find_one(root, glob)?, *extension)))
        .collect()
}

/// Stages `platform`'s artifacts from the build output under `root` into
/// the flat staged directory under `root`, returning the paths written.
/// Every expected output must match exactly one file: a Tauri change to what
/// the bundler exports fails the build here, not the publish.
pub fn stage(platform: Platform, tag: &str, root: &Path) -> Result<Vec<PathBuf>> {
    tag.parse::<Version>()?;
    let staged = root.join(STAGE_DIR);

    let mut copies = built_files(platform, root)?
        .into_iter()
        .map(|(source, extension)| (source, staged.join(file_name(tag, extension))))
        .collect::<Vec<_>>();
    if platform.is_ios() {
        let plist = find_one(root, APP_STORE_INFO_GLOB)?;
        copies.push((plist, staged.join(APP_STORE_INFO)));
    }

    std::fs::create_dir_all(&staged).with_context(|| format!("creating {}", staged.display()))?;
    for (source, destination) in &copies {
        std::fs::copy(source, destination).with_context(|| {
            format!("copying {} to {}", source.display(), destination.display())
        })?;
    }

    Ok(copies
        .into_iter()
        .map(|(_, destination)| destination)
        .collect())
}

/// Every file in the staged directory `dir`, paired with the key it is
/// stored at: the flat artifacts, then the listing beneath `listing/`;
/// [`APP_STORE_INFO`] is skipped. Refuses any other subdirectory, a flat
/// file not named for `tag` with an extension one of `channel`'s required
/// targets publishes, a listing file that is neither a PNG under
/// `metadata/` nor a top-level sheet, a stage with no artifacts, and one
/// with no listing.
pub fn staged_files(dir: &Path, channel: Channel, tag: &str) -> Result<Vec<(PathBuf, String)>> {
    let keys = published_keys(channel, tag)?;
    let listing = dir.join(LISTING);

    let mut entries = std::fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<Vec<_>>>()
        .with_context(|| format!("reading {}", dir.display()))?;
    entries.sort();

    let mut files = Vec::new();
    for path in entries {
        if path == listing && path.is_dir() {
            continue;
        }
        let name = path.file_name().and_then(|name| name.to_str());
        if path.is_dir() || name.is_none() {
            bail!("{} is not a staged file", path.display());
        }
        let name = name.expect("checked above");
        if name == APP_STORE_INFO {
            continue;
        }
        let key = keys
            .get(name)
            .with_context(|| format!("{} is not a published artifact of {tag}", path.display()))?;
        files.push((path, key.clone()));
    }

    if files.is_empty() {
        bail!("nothing staged in {}", dir.display());
    }

    let listed = if listing.is_dir() {
        matching(&listing, "**/*")?
    } else {
        Vec::new()
    };
    if listed.is_empty() {
        bail!(
            "{} holds no listing; stage one with `release distributables rename --listing`",
            dir.display()
        );
    }
    let prefix = listing_prefix(channel, tag)?;
    for (path, relative) in listed {
        if !is_listing_file(&relative) {
            bail!("{} is not a listing file", path.display());
        }
        files.push((path, format!("{prefix}{relative}")));
    }
    Ok(files)
}

/// Resolves `pattern`, relative to `root`, to exactly one file. The bundler
/// produces one file per glob per build; more or fewer is a build gone
/// wrong, not a selection to make.
pub fn find_one(root: &Path, pattern: &str) -> Result<PathBuf> {
    let root = glob::Pattern::escape(&root.to_string_lossy());
    let pattern = format!("{root}/{pattern}");
    let mut matches = glob::glob(&pattern)
        .with_context(|| format!("`{pattern}` is not a valid glob"))?
        .collect::<std::result::Result<Vec<_>, _>>()
        .with_context(|| format!("reading glob matches for `{pattern}`"))?;

    match matches.len() {
        1 => Ok(matches.remove(0)),
        0 => bail!("no file matches `{pattern}`"),
        _ => bail!("`{pattern}` matched more than one file: {matches:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strum::IntoEnumIterator as _;

    /// A scratch directory, removed on drop.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new() -> Self {
            let dir =
                std::env::temp_dir().join(format!("xtask-artifacts-{}", uuid::Uuid::new_v4()));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn touch(&self, relative: &str) {
            let path = self.0.join(relative);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, relative).unwrap();
        }

        /// Writes a file matching `glob`, its contents naming the glob.
        fn build(&self, glob: &str) {
            let path = self
                .0
                .join(glob.replace("**", "arm64").replace('*', "universal"));
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, glob).unwrap();
        }

        /// What `platform`'s build leaves behind.
        fn build_platform(&self, platform: Platform) {
            for glob in platform
                .published_globs()
                .iter()
                .chain(platform.updater_globs())
            {
                self.build(glob);
            }
            if platform.is_ios() {
                self.build(APP_STORE_INFO_GLOB);
            }
        }

        /// A fastlane directory after `xfastlane prepare`: the inputs it
        /// read, the listing it rendered, and the copy beside it.
        fn render_listing(&self) {
            for path in [
                "res/apple-iphone-17-pro.png",
                "res/exports/backdrop.png",
                "captures/ios/en-US/library.png",
                "metadata/android/en-US/full_description.txt",
                "metadata/android/en-US/images/icon.png",
                "metadata/android/en-US/images/phoneScreenshots/01-overview.png",
                "metadata/ios/screenshots/en-US/01-overview.png",
                "en-US.html",
                "en-US.toml",
            ] {
                self.touch(&format!("{FASTLANE_DIR}/{path}"));
            }
        }

        fn relative(&self, paths: Vec<PathBuf>) -> Vec<String> {
            let mut relative = paths
                .iter()
                .map(|p| {
                    p.strip_prefix(&self.0)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned()
                })
                .collect::<Vec<_>>();
            relative.sort();
            relative
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// clap's default kebab-case rename mishandles the embedded "OS" in
    /// `macOS`/`iOS`; the explicit `#[value(name = ...)]` overrides must
    /// keep every platform's CLI spelling equal to its job-id slug.
    #[test]
    fn every_platform_s_cli_value_matches_its_slug() {
        use clap::ValueEnum as _;
        for platform in Platform::iter() {
            let value = platform
                .to_possible_value()
                .unwrap_or_else(|| panic!("{platform} has no clap value"));
            assert_eq!(value.get_name(), platform.slug(), "{platform}");
        }
    }

    #[test]
    fn published_globs_pair_with_published_extensions() {
        for platform in Platform::iter() {
            assert_eq!(
                platform.published_globs().len(),
                platform.published_target().extensions.len(),
                "{platform}"
            );
        }
    }

    /// `built_files` chains the installer and the updater sets; this pins
    /// how many files each platform actually contributes to it — installer
    /// count, then updater count, so the split stays legible.
    #[test]
    fn every_platform_uploads_its_installer_and_its_updater_artifacts() {
        let counts = [
            (Platform::macOS, 1, 2),
            (Platform::Linux, 3, 3),
            (Platform::Windows, 1, 1),
            (Platform::Android, 2, 0),
            (Platform::iOS, 1, 0),
        ];
        for (platform, installers, updater_files) in counts {
            assert_eq!(
                platform.published_target().extensions.len(),
                installers,
                "{platform} installer count"
            );
            assert_eq!(
                platform.updater_extensions().len(),
                updater_files,
                "{platform} updater file count"
            );
        }
    }

    #[test]
    fn the_object_key_matches_the_design_s_layout() {
        assert_eq!(
            object_key(
                Channel::Stable,
                "v0.1.x",
                &Platform::macOS.published_target(),
                "v0.1.1",
                "dmg"
            ),
            "stable/v0.1.x/macos/arm64/waypoints-v0.1.1.dmg"
        );
    }

    /// Every key a required target publishes is expected — installers and
    /// updater artifacts alike — so a full release is never refused, and a
    /// shortfall run withdraws every key it could have written.
    #[test]
    fn published_keys_cover_every_required_target_and_extension() {
        let keys = published_keys(Channel::Nightly, "v0.2.0-nightly.20261019").unwrap();
        let count = Channel::Nightly
            .required_targets()
            .iter()
            .map(|p| p.published_target().extensions.len() + p.updater_extensions().len())
            .sum::<usize>();
        assert_eq!(keys.len(), count);
        assert_eq!(
            keys["waypoints-v0.2.0-nightly.20261019.app.tar.gz"],
            "nightly/v0.2.x/macos/arm64/waypoints-v0.2.0-nightly.20261019.app.tar.gz"
        );

        let stable = published_keys(Channel::Stable, "v0.1.1").unwrap();
        for key in [
            "stable/v0.1.x/macos/arm64/waypoints-v0.1.1.dmg",
            "stable/v0.1.x/android/arm64/waypoints-v0.1.1.apk",
            "stable/v0.1.x/android/arm64/waypoints-v0.1.1.aab",
            "stable/v0.1.x/macos/arm64/waypoints-v0.1.1.app.tar.gz",
            "stable/v0.1.x/linux/amd64/waypoints-v0.1.1.rpm.sig",
        ] {
            assert!(stable.values().any(|k| k == key), "{key}");
        }
    }

    #[test]
    fn published_keys_stay_under_the_channel_s_own_prefix() {
        for key in published_keys(Channel::Nightly, "v0.2.0-nightly.20261019")
            .unwrap()
            .into_values()
        {
            assert!(key.starts_with("nightly/"), "{key}");
        }
    }

    #[test]
    fn every_platform_stages_flat_under_its_published_names() {
        let expected: [(Platform, &[&str]); 5] = [
            (
                Platform::macOS,
                &[
                    "release/waypoints-v0.1.1.app.tar.gz",
                    "release/waypoints-v0.1.1.app.tar.gz.sig",
                    "release/waypoints-v0.1.1.dmg",
                ],
            ),
            (
                Platform::Linux,
                &[
                    "release/waypoints-v0.1.1.AppImage",
                    "release/waypoints-v0.1.1.AppImage.sig",
                    "release/waypoints-v0.1.1.deb",
                    "release/waypoints-v0.1.1.deb.sig",
                    "release/waypoints-v0.1.1.rpm",
                    "release/waypoints-v0.1.1.rpm.sig",
                ],
            ),
            (
                Platform::Windows,
                &[
                    "release/waypoints-v0.1.1.exe",
                    "release/waypoints-v0.1.1.exe.sig",
                ],
            ),
            (
                Platform::Android,
                &[
                    "release/waypoints-v0.1.1.aab",
                    "release/waypoints-v0.1.1.apk",
                ],
            ),
            (
                Platform::iOS,
                &["release/AppStoreInfo.plist", "release/waypoints-v0.1.1.ipa"],
            ),
        ];
        assert_eq!(expected.len(), Platform::iter().count());

        for (platform, paths) in expected {
            let tree = Scratch::new();
            tree.build_platform(platform);
            let staged = stage(platform, "v0.1.1", &tree.0).unwrap();
            assert_eq!(tree.relative(staged), paths, "{platform}");
        }
    }

    /// The bytes are the build's own: macOS's updater payload is the
    /// `.app.tar.gz`, not the signature beside it.
    #[test]
    fn a_staged_file_is_a_copy_of_its_build_output() {
        let tree = Scratch::new();
        tree.build_platform(Platform::macOS);
        stage(Platform::macOS, "v0.1.1", &tree.0).unwrap();
        let payload = tree.0.join("release/waypoints-v0.1.1.app.tar.gz");
        assert_eq!(
            std::fs::read_to_string(payload).unwrap(),
            "target/release/bundle/macos/*.tar.gz"
        );
    }

    /// A Tauri change to what the bundler exports — a file gone, or a
    /// second where one was expected — fails the build at the rename.
    #[test]
    fn an_unexpected_export_fails_the_stage() {
        let missing = Scratch::new();
        missing.build(Platform::Android.published_globs()[0]);
        assert!(stage(Platform::Android, "v0.1.1", &missing.0).is_err());

        let ambiguous = Scratch::new();
        ambiguous.build_platform(Platform::Linux);
        ambiguous.build("target/release/bundle/appimage/second.AppImage");
        let error = stage(Platform::Linux, "v0.1.1", &ambiguous.0).unwrap_err();
        assert!(error.to_string().contains("more than one"), "{error}");
    }

    #[test]
    fn an_ios_build_without_its_app_store_description_fails_the_stage() {
        let tree = Scratch::new();
        tree.build(Platform::iOS.published_globs()[0]);
        let error = stage(Platform::iOS, "v0.1.1", &tree.0).unwrap_err();
        assert!(error.to_string().contains("AppStoreInfo.plist"), "{error}");
    }

    /// Every platform's stage, and the listing's, merge into one directory
    /// that is exactly what `release distributables upload --from` accepts.
    #[test]
    fn the_merged_stage_uploads_as_staged() {
        let tree = Scratch::new();
        for platform in Platform::iter() {
            tree.build_platform(platform);
            stage(platform, "v0.1.1", &tree.0).unwrap();
        }
        tree.render_listing();
        let listing = stage_listing(&tree.0).unwrap();

        let staged = staged_files(&tree.0.join(STAGE_DIR), Channel::Stable, "v0.1.1").unwrap();
        let count = Platform::iter()
            .map(|p| p.published_target().extensions.len() + p.updater_extensions().len())
            .sum::<usize>();
        assert_eq!(staged.len(), count + listing.len());
    }

    /// Each extension belongs to one platform, so a flat name files itself;
    /// the App Store description beside the ipa is skipped, and the
    /// listing follows under its own prefix.
    #[test]
    fn a_staged_file_is_filed_by_its_extension() {
        let staged = Scratch::new();
        staged.touch("waypoints-v0.1.1.dmg");
        staged.touch("waypoints-v0.1.1.app.tar.gz.sig");
        staged.touch("waypoints-v0.1.1.aab");
        staged.touch(APP_STORE_INFO);
        staged.touch("listing/metadata/ios/screenshots/en-US/01-overview.png");
        staged.touch("listing/en-US.html");

        let keys = staged_files(&staged.0, Channel::Stable, "v0.1.1")
            .unwrap()
            .into_iter()
            .map(|(_, key)| key)
            .collect::<Vec<_>>();
        assert_eq!(
            keys,
            [
                "stable/v0.1.x/android/arm64/waypoints-v0.1.1.aab",
                "stable/v0.1.x/macos/arm64/waypoints-v0.1.1.app.tar.gz.sig",
                "stable/v0.1.x/macos/arm64/waypoints-v0.1.1.dmg",
                "stable/v0.1.x/listing/v0.1.1/en-US.html",
                "stable/v0.1.x/listing/v0.1.1/metadata/ios/screenshots/en-US/01-overview.png",
            ]
        );
    }

    /// The stage takes what the render wrote for the stores, and nothing
    /// it read: no frame, capture, or copy.
    #[test]
    fn the_listing_stage_takes_only_the_rendered_images_and_sheets() {
        let tree = Scratch::new();
        tree.render_listing();
        let staged = stage_listing(&tree.0).unwrap();
        assert_eq!(
            tree.relative(staged),
            [
                "release/listing/en-US.html",
                "release/listing/metadata/android/en-US/images/icon.png",
                "release/listing/metadata/android/en-US/images/phoneScreenshots/01-overview.png",
                "release/listing/metadata/ios/screenshots/en-US/01-overview.png",
            ]
        );
    }

    #[test]
    fn an_unrendered_listing_fails_the_stage() {
        let tree = Scratch::new();
        tree.touch(&format!("{FASTLANE_DIR}/res/apple-iphone-17-pro.png"));
        let error = stage_listing(&tree.0).unwrap_err();
        assert!(error.to_string().contains("xfastlane prepare"), "{error}");
    }

    /// The commands walk from `.`, a prefix glob drops from what it yields.
    #[test]
    fn a_walk_from_the_working_directory_keeps_its_relative_paths() {
        let found = matching(Path::new("./src/releases"), "distributables.rs").unwrap();
        let relative = found.into_iter().map(|(_, r)| r).collect::<Vec<_>>();
        assert_eq!(relative, ["distributables.rs"]);
    }

    /// A listing sits beneath its release's own prefix, deeper than any
    /// artifact, and is never one of the keys a release publishes.
    #[test]
    fn the_listing_is_kept_under_its_release_s_prefix() {
        let tag = "v0.1.0-pre.2";
        let prefix = listing_prefix(Channel::Preview, tag).unwrap();
        assert_eq!(prefix, "preview/v0.1.x/listing/v0.1.0-pre.2/");
        for key in published_keys(Channel::Preview, tag).unwrap().into_values() {
            assert!(!key.starts_with(&prefix), "{key}");
        }
    }

    /// The structural guard on what leaves the runner: a frame or capture
    /// staged by hand is refused by name, as is the listing's copy.
    #[test]
    fn a_hand_staged_input_is_refused_by_name() {
        for foreign in [
            "listing/res/x.png",
            "listing/captures/ios/en-US/library.png",
            "listing/metadata/android/en-US/full_description.txt",
        ] {
            let staged = Scratch::new();
            staged.touch("waypoints-v0.1.1.dmg");
            staged.touch("listing/en-US.html");
            staged.touch(foreign);
            let error = staged_files(&staged.0, Channel::Stable, "v0.1.1").unwrap_err();
            assert!(
                error
                    .to_string()
                    .contains(&format!("{foreign} is not a listing file")),
                "{foreign}: {error}"
            );
        }
    }

    /// Every release ships its listing.
    #[test]
    fn a_stage_without_its_listing_is_refused() {
        let staged = Scratch::new();
        staged.touch("waypoints-v0.1.1.dmg");
        let error = staged_files(&staged.0, Channel::Stable, "v0.1.1").unwrap_err();
        assert!(error.to_string().contains("holds no listing"), "{error}");
    }

    /// The manifest hashes the artifacts it derives by name, so a listing
    /// beside them changes nothing it advertises.
    #[test]
    fn the_manifest_never_names_the_listing() {
        use crate::releases::manifest::{Manifest, fixture};

        let tag = "v0.1.1";
        let version = tag.parse::<Version>().unwrap();
        let staged = Scratch::new();
        fixture::stage(&staged.0, Channel::Stable, tag);
        let without = Manifest::build(Channel::Stable, &version, &staged.0)
            .unwrap()
            .render()
            .unwrap();

        staged.touch("listing/en-US.html");
        staged.touch("listing/metadata/ios/screenshots/en-US/01-overview.png");
        let with = Manifest::build(Channel::Stable, &version, &staged.0)
            .unwrap()
            .render()
            .unwrap();
        assert_eq!(with, without);
    }

    #[test]
    fn a_file_the_scheme_would_not_produce_is_refused() {
        for foreign in [
            // another tag
            "waypoints-v0.1.0.dmg",
            // a file no build publishes: Tauri v1's updater payload shape
            "waypoints-v0.1.1.AppImage.tar.gz",
            // an unrenamed bundler output
            "Waypoints (Nightly)_0.1.0-nightly_aarch64.dmg",
        ] {
            let staged = Scratch::new();
            staged.touch("waypoints-v0.1.1.dmg");
            staged.touch(foreign);
            let error = staged_files(&staged.0, Channel::Stable, "v0.1.1").unwrap_err();
            assert!(
                error.to_string().contains("is not a published artifact"),
                "{foreign}: {error}"
            );
        }
    }

    /// The staged tree is flat; a nested directory is a build that skipped
    /// its rename.
    #[test]
    fn a_nested_directory_is_refused() {
        let staged = Scratch::new();
        staged.touch("waypoints-v0.1.1.dmg");
        staged.touch("dmg/waypoints-v0.1.1.dmg");
        let error = staged_files(&staged.0, Channel::Stable, "v0.1.1").unwrap_err();
        assert!(error.to_string().contains("not a staged file"), "{error}");
    }

    #[test]
    fn an_empty_staging_directory_is_refused() {
        let staged = Scratch::new();
        assert!(staged_files(&staged.0, Channel::Stable, "v0.1.1").is_err());
    }
}
