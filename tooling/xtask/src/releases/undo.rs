// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Undoing a withdrawn release's bump. Every tag but a nightly's is minted
//! from a version write that landed on its series by pull request; when the
//! release built from it is withdrawn, the write goes back the same way —
//! reverted into the working tree for the pull-request action, since the
//! series is protected — or the series keeps declaring a version no tag
//! names, which every bump refuses until the revert lands. A `-pre.1` is
//! reverted on its series like any preview: the cut it may follow stays, and
//! the next preview bump resumes it.

use crate::{
    constants::{APP_MANIFEST, RELEASE_UNDO_HEAD_PREFIX},
    releases::{index, landing::Landing, version::Version},
    templates,
};
use anyhow::{Context as _, Result, bail};
use std::{path::Path, process::Command};
use tera::context;

/// What undoing a tag's bump takes: one write, reverted on its series.
#[derive(Debug, PartialEq, Eq)]
pub struct Undo {
    pub version: Version,
    /// The merge commit of the write declaring `version`.
    pub commit: String,
    /// The series `version` names, where the write landed.
    pub series: String,
}

/// Plans the undo of `tag`'s bump at `commit`, in the repository at `root`.
/// Refuses a nightly, which no write declared, and a commit that is not the
/// merge of the write declaring the tag's version: the tree at the commit has
/// to declare it and its first parent has not to.
pub fn plan(root: &Path, tag: &str, commit: &str) -> Result<Undo> {
    let version = Version::from_tag(tag)?;
    if version.is_nightly() {
        bail!(
            "{tag} is a nightly, which no write declared; a nightly is withdrawn by deleting its tag"
        );
    }
    let declared = app_version_at(root, commit)?;
    if declared != version {
        bail!(
            "{commit} declares {declared}, not {version}; the commit to undo is the merge of the write declaring {tag}"
        );
    }
    let parent = git(root, &["rev-parse", &format!("{commit}^1")])?;
    if app_version_at(root, &parent)? == version {
        bail!(
            "{commit}'s first parent already declares {version}; the commit to undo is the merge of the write declaring {tag}"
        );
    }

    let series = version.release_branch();
    Ok(Undo {
        version,
        commit: commit.to_owned(),
        series,
    })
}

/// Reverts `commit`, a merge, into the working tree at `root` without
/// committing — the pull-request action commits what is left there — and
/// returns the paths the revert changed.
pub fn revert(root: &Path, commit: &str) -> Result<Vec<String>> {
    git(root, &["revert", "--no-commit", "-m", "1", commit])?;
    let changed = git(root, &["diff", "--cached", "--name-only"])?;
    Ok(changed.lines().map(str::to_owned).collect())
}

impl Undo {
    /// The pull request that lands the revert on the series, committing
    /// `paths`.
    pub fn landing(&self, paths: &[String]) -> Landing {
        let title = templates::must(
            "commit.undo",
            context! { version => &self.version.to_string(), branch => &self.series },
        );
        Landing::new(
            format!("{RELEASE_UNDO_HEAD_PREFIX}{}", self.series),
            title,
            paths,
        )
    }
}

/// The app version the tree at `rev` declares.
fn app_version_at(root: &Path, rev: &str) -> Result<Version> {
    let manifest = git(root, &["show", &format!("{rev}:{APP_MANIFEST}")])
        .with_context(|| format!("{rev} carries no {APP_MANIFEST}"))?;
    index::manifest_version(&manifest)
}

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .with_context(|| format!("running `git {}`", args.join(" ")))?;
    if !output.status.success() {
        bail!(
            "`git {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8(output.stdout)
        .context("git's output is not UTF-8")?
        .trim()
        .to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{constants::GROUP_FILE, release_groups::GroupFile, releases::index::fixture::Repo};

    fn group_file(app: &str, bedrock: &str) -> String {
        format!(
            r#"
            [bookkeeping]
            paths = [ "distribution/nix/releases/" ]
            bot-subjects = [ "chore(release):" ]

            [group.bedrock]
            version = "{bedrock}"
            members = [ "crates/bedrock" ]
            tag = "bedrock-v{{version}}"
            fixtures = "covenant/fixtures/bedrock/"

            [group.waypoints]
            version = "{app}"
            members = [ "src-tauri" ]
            tag = "v{{version}}"
            fixtures = "covenant/fixtures/waypoints/"
            "#
        )
    }

    fn manifest(name: &str, version: &str) -> String {
        format!("[package]\nname = \"{name}\"\nversion = \"{version}\"\n")
    }

    /// Writes the app and `bedrock` at the given versions, as one commit.
    fn declare(repo: &Repo, app: &str, bedrock: &str, subject: &str) {
        repo.write(GROUP_FILE, &group_file(app, bedrock));
        repo.write(APP_MANIFEST, &manifest("Waypoints", app));
        repo.write("crates/bedrock/Cargo.toml", &manifest("bedrock", bedrock));
        repo.commit_all(subject);
    }

    /// Lands `subject`'s write on `base` as a pull request does: on a branch,
    /// then a merge commit.
    fn land(repo: &Repo, base: &str, app: &str, bedrock: &str, subject: &str) -> String {
        repo.git(&["checkout", "-q", base]);
        repo.git(&["checkout", "-q", "-b", "write"]);
        declare(repo, app, bedrock, subject);
        repo.git(&["checkout", "-q", base]);
        repo.git(&["merge", "-q", "--no-ff", "-m", subject, "write"]);
        repo.git(&["branch", "-q", "-D", "write"]);
        repo.head()
    }

    /// A cut of `0.2.0`: `main`'s write moves the app to `0.3.0-nightly` and
    /// mints `bedrock-v0.1.1` under a summary, and `v0.2.x` starts there,
    /// declaring `main`'s nightly version until its first preview lands.
    fn cut(repo: &Repo) {
        declare(repo, "0.2.0-nightly", "0.1.0", "feat: first");
        land(
            repo,
            "main",
            "0.3.0-nightly",
            "0.1.1",
            "summary: cut 0.2.0-pre.1",
        );
        repo.tag("bedrock-v0.1.1");
        repo.branch("v0.2.x");
    }

    /// The undo names the write and its series and nothing else, and the
    /// revert leaves the series at the nightly version it was cut with.
    fn assert_reverted_on_the_series(repo: &Repo, write: &str) {
        let undo = plan(repo.root(), "v0.2.0-pre.1", write).unwrap();
        assert_eq!(undo.version.to_string(), "0.2.0-pre.1");
        assert_eq!(undo.commit, write);
        assert_eq!(undo.series, "v0.2.x");

        let paths = revert(repo.root(), write).unwrap();
        assert_eq!(paths, [APP_MANIFEST, GROUP_FILE]);
        let file = GroupFile::parse(&repo.read(GROUP_FILE)).unwrap();
        assert_eq!(file.app_version().unwrap().to_string(), "0.3.0-nightly");

        let landing = undo.landing(&paths);
        assert_eq!(landing.head, "botswain/release-undo/v0.2.x");
        assert_eq!(
            landing.title,
            "chore(release): revert 0.2.0-pre.1 on v0.2.x"
        );
    }

    /// A series write — an advance here — is reverted into the series'
    /// working tree, and its landing names the series.
    #[test]
    fn a_series_write_is_reverted_into_the_tree_with_its_landing() {
        let repo = Repo::new();
        declare(
            &repo,
            "0.2.0-pre.1",
            "0.1.0",
            "chore(release): v0.2.x preview 0.2.0-pre.1",
        );
        repo.branch("v0.2.x");
        let write = land(
            &repo,
            "v0.2.x",
            "0.2.0-pre.2",
            "0.1.0",
            "chore(release): v0.2.x preview 0.2.0-pre.2",
        );
        repo.tag("v0.2.0-pre.2");

        let undo = plan(repo.root(), "v0.2.0-pre.2", &write).unwrap();
        assert_eq!(undo.series, "v0.2.x");

        let paths = revert(repo.root(), &write).unwrap();
        assert_eq!(paths, [APP_MANIFEST, GROUP_FILE]);
        let file = GroupFile::parse(&repo.read(GROUP_FILE)).unwrap();
        assert_eq!(file.app_version().unwrap().to_string(), "0.2.0-pre.1");

        let landing = undo.landing(&paths);
        assert_eq!(landing.head, "botswain/release-undo/v0.2.x");
        assert_eq!(
            landing.title,
            "chore(release): revert 0.2.0-pre.2 on v0.2.x"
        );
        assert_eq!(
            landing.paths,
            "src-tauri/Cargo.toml,tooling/release-groups.toml"
        );
    }

    /// A `-pre.1` whose first parent is the cut's summary merge on `main` —
    /// 2026-11-28's shape — is reverted on the series alone: the cut's `main`
    /// write, its library tag, and the series stay for a preview bump to
    /// resume.
    #[test]
    fn a_first_preview_on_the_cut_is_reverted_on_its_series_alone() {
        let repo = Repo::new();
        cut(&repo);
        let write = land(
            &repo,
            "v0.2.x",
            "0.2.0-pre.1",
            "0.1.1",
            "chore(release): v0.2.x preview 0.2.0-pre.1",
        );

        assert_reverted_on_the_series(&repo, &write);
    }

    /// A `-pre.1` whose first parent is a cherry-pick's merge on the series —
    /// 2026-12-08's shape — is reverted on the series alone, and the
    /// cherry-pick stays.
    #[test]
    fn a_first_preview_after_a_cherry_pick_is_reverted_on_its_series_alone() {
        let repo = Repo::new();
        cut(&repo);
        repo.branch("pick");
        repo.commit("crates/bedrock/src/fix.rs", "fix(bedrock): a cherry-pick");
        repo.git(&["checkout", "-q", "v0.2.x"]);
        repo.git(&[
            "merge",
            "-q",
            "--no-ff",
            "-m",
            "fix(bedrock): a cherry-pick",
            "pick",
        ]);
        let pick = repo.head();
        let write = land(
            &repo,
            "v0.2.x",
            "0.2.0-pre.1",
            "0.1.1",
            "chore(release): v0.2.x preview 0.2.0-pre.1",
        );
        assert_eq!(repo.git(&["rev-parse", &format!("{write}^1")]), pick);

        assert_reverted_on_the_series(&repo, &write);
        assert_eq!(
            repo.read("crates/bedrock/src/fix.rs"),
            "fix(bedrock): a cherry-pick"
        );
    }

    /// A nightly has no write to revert; it is withdrawn by deleting its tag.
    #[test]
    fn a_nightly_tag_is_refused() {
        let repo = Repo::new();
        declare(&repo, "0.2.0-nightly", "0.1.0", "feat: first");
        let error = plan(repo.root(), "v0.2.0-nightly.20261125", &repo.head())
            .unwrap_err()
            .to_string();
        assert!(error.contains("nightly"), "{error}");
    }

    /// The commit has to be the merge of the write: its tree declares the
    /// version, and its first parent's does not.
    #[test]
    fn a_commit_that_is_not_the_write_s_merge_is_refused() {
        let repo = Repo::new();
        declare(
            &repo,
            "0.2.0-pre.1",
            "0.1.0",
            "chore(release): v0.2.x preview 0.2.0-pre.1",
        );
        repo.branch("v0.2.x");
        let write = land(
            &repo,
            "v0.2.x",
            "0.2.0-pre.2",
            "0.1.0",
            "chore(release): v0.2.x preview 0.2.0-pre.2",
        );
        repo.commit("docs/a.md", "docs: after the write");
        let later = repo.head();

        // A later commit declares the version, but so does its parent.
        let error = plan(repo.root(), "v0.2.0-pre.2", &later)
            .unwrap_err()
            .to_string();
        assert!(error.contains("first parent already declares"), "{error}");

        // The write's merge declares a version the tag does not name.
        let error = plan(repo.root(), "v0.2.0-pre.3", &write)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("declares 0.2.0-pre.2, not 0.2.0-pre.3"),
            "{error}"
        );
    }
}
