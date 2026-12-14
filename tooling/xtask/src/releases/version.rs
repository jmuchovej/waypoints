// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One reading of a version for every release task.
//!
//! A version names its own channel (a `nightly` prerelease is nightly, any
//! other prerelease a preview, none stable) and its own series (the
//! `v{major}.{minor}.x` branch every release of one minor shares). Deriving
//! both here means the uploader, the manifest writer, the index, and the
//! planners can never disagree about the same tag — and, applied to a
//! manifest rather than a tag, it is how a tree says which channel it ships
//! as. `distribution/nix/channel.nix` is the same reading for the overlay.
//!
//! A version also knows how to make each [`Transition`] of the release cycle:
//! see [`Version::transition`]. A nightly is not a transition but a date:
//! see [`Version::nightly`].

use crate::Channel;
use anyhow::{Context as _, Result, bail};
use cargo_metadata::semver::{self, Prerelease};
use chrono::NaiveDate;
use clap::ValueEnum;
use derive_more::{AsMut, AsRef, Deref, From, Into};
use next_version::{NextVersion, VersionUpdater};
use std::{fmt, str::FromStr};
use strum::{EnumIter, IntoEnumIterator as _};

/// The prerelease identifier every preview carries.
pub const PRE: &str = "pre";

/// The prerelease identifier every nightly carries.
pub const NIGHTLY: &str = "nightly";

/// A stable's build counter, above every preview's.
const STABLE_BUILD: u64 = 99;
/// The last preview counter a version has build numbers for.
const MAX_PREVIEW: u64 = 98;
/// The last major with build numbers: one more would pass Android's ceiling.
const MAX_MAJOR: u64 = 19;
/// The last minor, and the last patch, with build numbers.
const MAX_MINOR_PATCH: u64 = 999;

/// The four ref-minting transitions of a release cycle, in the order a
/// version meets them.
///
/// One branch exists per minor version, `v{major}.{minor}.x`. It is cut from
/// `main` as a preview, advances through `-pre.N` while it stabilises, is
/// promoted in place to stable, and then takes patches until the next minor
/// supersedes it.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, EnumIter, ValueEnum, serde::Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Transition {
    /// Branch `main` into a new preview line.
    Cut,
    /// Take the next `-pre.N` on the current preview branch.
    Advance,
    /// Drop the prerelease suffix, making this branch stable.
    Promote,
    /// Take the next patch on a stable branch.
    Patch,
    /// Finish a cut whose series write never landed: the series exists and
    /// still declares `main`'s nightly version, and takes its own `-pre.1`.
    Resume,
}

/// A version read the way the release tasks read one. Dereferences to the
/// [`semver::Version`] it wraps, so the semver fields stay reachable.
///
/// Two spellings parse: [`Version::parse`] takes a bare version, and
/// [`FromStr`] (so `"v0.1.1".parse()`) takes a tag, since every task that
/// reads one from the command line is handed a tag.
#[derive(Deref, Into, From, AsRef, AsMut, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(semver::Version);

impl Version {
    pub fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self(semver::Version::new(major, minor, patch))
    }

    /// Parses a bare version, `0.1.1`.
    pub fn parse(version: &str) -> Result<Self> {
        semver::Version::parse(version)
            .with_context(|| format!("`{version}` is not a valid version"))
            .map(Self)
    }

    /// Strips the tag's leading `v` and parses the rest — the one rule every
    /// task that reads a tag follows.
    pub fn from_tag(tag: &str) -> Result<Self> {
        let version = tag
            .strip_prefix('v')
            .with_context(|| format!("tag `{tag}` has no leading `v`"))?;
        Self::parse(version).with_context(|| format!("tag `{tag}` is not a valid version"))
    }

    /// The tag this version is published under: `v{version}`.
    pub fn tag(&self) -> String {
        format!("v{self}")
    }

    pub fn channel(&self) -> Channel {
        match self.pre.split('.').next().unwrap_or_default() {
            "" => Channel::Stable,
            NIGHTLY => Channel::Nightly,
            _ => Channel::Preview,
        }
    }

    pub fn is_stable(&self) -> bool {
        self.channel().is_stable()
    }

    pub fn is_preview(&self) -> bool {
        self.channel().is_preview()
    }

    pub fn is_nightly(&self) -> bool {
        self.channel().is_nightly()
    }

    /// The branch this version belongs to. Every patch and preview of one
    /// minor shares a branch, which is what lets a preview be promoted in
    /// place.
    pub fn release_branch(&self) -> String {
        format!("v{}.{}.x", self.major, self.minor)
    }

    /// The release store's series prefix: the same `v{major}.{minor}.x` as
    /// [`release_branch`](Self::release_branch), under the name the store's
    /// key layout uses for it. One minor line holds every channel's versions,
    /// which is why the channel still has to lead the key — see the design's
    /// "Channel leads the key" decision.
    pub fn series(&self) -> String {
        self.release_branch()
    }

    /// The release this version is a view of: the version with any suffix
    /// stripped.
    pub fn target(&self) -> Self {
        Self::new(self.major, self.minor, self.patch)
    }

    /// The version `transition` leads to from this one.
    ///
    /// Only a cut needs anything beyond the version: it is measured from the
    /// last stable release, and `commits` — the work since it — decide the
    /// target, because `main`'s own version is provisional. The other three
    /// are mechanical and ignore `commits`: a release branch carries
    /// cherry-picks whose messages describe the original change rather than
    /// its severity as a backport.
    pub fn transition(&self, transition: Transition, commits: &[String]) -> Result<Self> {
        match transition {
            Transition::Cut => self.cut(commits),
            Transition::Advance => self.advance(),
            Transition::Promote => self.promote(),
            Transition::Patch => self.patch(),
            Transition::Resume => Err(anyhow::anyhow!(
                "a resume takes its version from the series' name, not from `{self}`; see `Version::from_series_branch`"
            )),
        }
    }

    /// The first version a series takes: `v0.3.x` → `0.3.0-pre.1`, read off
    /// the branch's name. A cut computes it from history; a resume, finishing
    /// a cut whose series write never landed, has only the branch to read.
    pub fn from_series_branch(branch: &str) -> Result<Self> {
        let (major, minor) = branch
            .strip_prefix('v')
            .and_then(|rest| rest.strip_suffix(".x"))
            .and_then(|rest| rest.split_once('.'))
            .with_context(|| format!("`{branch}` is not a `v{{major}}.{{minor}}.x` series"))?;
        let mut version = semver::Version::new(
            major
                .parse()
                .with_context(|| format!("`{branch}`: `{major}` is not a major"))?,
            minor
                .parse()
                .with_context(|| format!("`{branch}`: `{minor}` is not a minor"))?,
            0,
        );
        version.pre = Prerelease::new(&format!("{PRE}.1"))
            .with_context(|| format!("`{PRE}.1` is not a valid prerelease"))?;
        Ok(Self(version))
    }

    /// `0.1.0` → `0.2.0-pre.1` after a feature, `0.1.1-pre.1` after fixes
    /// only: the first candidate for the release `commits` add up to. `self`
    /// is the last stable release — `0.0.0` before there is one.
    pub fn cut(&self, commits: &[String]) -> Result<Self> {
        let mut target = self.bumped(commits, true);
        target.pre = Prerelease::new(&format!("{PRE}.1"))
            .with_context(|| format!("`{PRE}.1` is not a valid prerelease"))?;
        Ok(Self(target))
    }

    /// `1.2.0` → `2.0.0-pre.1`: the first candidate of the next major, which
    /// only a person asks for. `self` is the last stable release.
    pub fn cut_major(&self) -> Result<Self> {
        let mut target = semver::Version::new(self.major + 1, 0, 0);
        target.pre = Prerelease::new(&format!("{PRE}.1"))
            .with_context(|| format!("`{PRE}.1` is not a valid prerelease"))?;
        Ok(Self(target))
    }

    /// A library line's next version after `commits`, as Cargo reads semver:
    /// a feature moves the patch and a break the minor before `1.0`, the
    /// minor and the major after. No prerelease — a library's tag is its
    /// release.
    pub fn next_library(&self, commits: &[String]) -> Self {
        Self(self.bumped(commits, false))
    }

    /// The conventional-commit bump `commits` add up to, from this version.
    /// `minor_for_features` is the app's rule: a feature moves the minor even
    /// before `1.0`, where a library right-shifts.
    fn bumped(&self, commits: &[String], minor_for_features: bool) -> semver::Version {
        VersionUpdater::new()
            .with_features_always_increment_minor(minor_for_features)
            .increment(self, commits)
    }

    /// `0.2.0-pre.1` → `0.2.0-pre.2`: [`next_preview`](Self::next_preview),
    /// refused on anything but a preview.
    pub fn advance(&self) -> Result<Self> {
        if !self.is_preview() {
            bail!("{self} is not a preview; `advance` only applies to one");
        }
        Ok(self.next_preview())
    }

    /// `0.2.0-pre.7` → `0.2.0`. The branch keeps its identity; only its role
    /// moves.
    pub fn promote(&self) -> Result<Self> {
        if self.is_stable() {
            bail!("{self} is already stable; nothing to promote");
        }
        let mut stable = self.0.clone();
        stable.pre = Prerelease::EMPTY;
        Ok(Self(stable))
    }

    /// `0.2.0` → `0.2.1`, for a stable branch taking a fix.
    pub fn patch(&self) -> Result<Self> {
        if !self.is_stable() {
            bail!("{self} is a preview; use `advance` instead of `patch`");
        }
        Ok(Self::new(self.major, self.minor, self.patch + 1))
    }

    /// Where `main` goes after cutting toward this target: provisionally the
    /// next minor, corrected by the next cut's commit history if the cycle
    /// turns out smaller. It carries the `nightly` suffix, which is how
    /// `main` names its channel; the nightly planner strips it to find the
    /// target.
    pub fn next_main(&self) -> Result<Self> {
        let mut next = semver::Version::new(self.major, self.minor + 1, 0);
        next.pre = Prerelease::new(NIGHTLY)
            .with_context(|| format!("`{NIGHTLY}` is not a valid prerelease"))?;
        Ok(Self(next))
    }

    /// `0.2.0-pre.1` → `0.2.0-pre.2`, `0.2.0-pre` → `0.2.0-pre.1`.
    ///
    /// Counts the trailing identifier rather than going through the
    /// commit-driven bumper: a backport's message describes the original
    /// change rather than its severity here, so advancing a preview is
    /// mechanical by design. `next_version` counts it the same way — a
    /// numeric tail moves, any other tail gains `.1` — and panics only on an
    /// empty prerelease, which [`advance`](Self::advance) refuses first. A
    /// nightly is not counted at all: see [`nightly`](Self::nightly).
    pub fn next_preview(&self) -> Self {
        Self(self.0.increment_prerelease())
    }

    /// The nightly of the release this version is a view of, dated `date`:
    /// `{target}-nightly.{YYYYMMDD}`, with no build metadata. The date is the
    /// whole identifier, so nightlies order by date and a day holds at most
    /// one.
    pub fn nightly(&self, date: NaiveDate) -> Result<Self> {
        let mut version: semver::Version = self.target().into();
        let identifier = format!("{NIGHTLY}.{}", date.format("%Y%m%d"));
        version.pre = Prerelease::new(&identifier)
            .with_context(|| format!("`{identifier}` is not a valid prerelease"))?;
        Ok(Self(version))
    }

    /// The date a published nightly is named by, refusing every other shape:
    /// the prerelease is exactly `nightly.{YYYYMMDD}` and nothing is attached
    /// as build metadata. A tag of the earlier `nightly.{N}+{date}` grammar
    /// fails here by name rather than being read.
    pub fn nightly_date(&self) -> Result<NaiveDate> {
        if !self.is_nightly() {
            bail!("{self} is not a nightly");
        }
        if !self.build.is_empty() {
            bail!("{self} carries build metadata; a nightly is `{{target}}-{NIGHTLY}.YYYYMMDD`");
        }
        let date = match self.pre.as_str().split_once('.') {
            Some((NIGHTLY, date))
                if date.len() == 8 && date.bytes().all(|b| b.is_ascii_digit()) =>
            {
                date
            }
            _ => bail!("{self} is not dated; a nightly is `{{target}}-{NIGHTLY}.YYYYMMDD`"),
        };
        NaiveDate::parse_from_str(date, "%Y%m%d")
            .with_context(|| format!("{self}: `{date}` is not a calendar date"))
    }

    /// The store build numbers this version yields, as `(android, ios)`.
    ///
    /// A nightly's come from its date. Android's `versionCode` is one integer,
    /// so it is the identifier itself; iOS's `CFBundleVersion` takes
    /// period-separated components, so the date is rebuilt as `YYYY.MM.DD`.
    ///
    /// A preview's or stable's come from the version, with n the preview's
    /// counter or 99 for a stable. Android's packs the version into fixed
    /// fields, major·10⁸ + minor·10⁵ + patch·10² + n, so codes climb as the
    /// versions do and stay under Android's 2_100_000_000 ceiling; iOS's is n,
    /// which only has to climb within one short version. A version too wide
    /// for those fields has no numbers.
    ///
    /// ```text
    /// 0.2.0-nightly.20260829  ->  20260829    2026.08.29
    /// 0.2.0-nightly.20260830  ->  20260830    2026.08.30
    /// 0.1.0-pre.3             ->  100003      3
    /// 0.1.0                   ->  100099      99
    /// 19.999.999              ->  1999999999  99
    /// ```
    pub fn build_numbers(&self) -> Result<(String, String)> {
        if self.is_nightly() {
            let date = self.nightly_date()?;
            return Ok((
                date.format("%Y%m%d").to_string(),
                date.format("%Y.%m.%d").to_string(),
            ));
        }
        if !self.build.is_empty() {
            bail!("{self} has no build numbers: it carries build metadata");
        }
        let n = if self.is_stable() {
            STABLE_BUILD
        } else {
            match self.pre.as_str().split_once('.') {
                Some((PRE, counter)) => counter.parse().ok(),
                _ => None,
            }
            .filter(|counter| (1..=MAX_PREVIEW).contains(counter))
            .with_context(|| {
                format!(
                    "{self} has no build numbers: a preview is `{PRE}.N`, N from 1 to {MAX_PREVIEW}"
                )
            })?
        };
        if self.major > MAX_MAJOR {
            bail!("{self} has no build numbers: the major is at most {MAX_MAJOR}");
        }
        if self.minor > MAX_MINOR_PATCH || self.patch > MAX_MINOR_PATCH {
            bail!("{self} has no build numbers: the minor and patch are at most {MAX_MINOR_PATCH}");
        }
        let code = self.major * 100_000_000 + self.minor * 100_000 + self.patch * 100 + n;
        Ok((code.to_string(), n.to_string()))
    }
}

/// Parses a tag, `v{version}`: see [`Version::from_tag`].
impl FromStr for Version {
    type Err = anyhow::Error;

    fn from_str(tag: &str) -> Result<Self> {
        Self::from_tag(tag)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> Version {
        Version::parse(text).unwrap()
    }
    fn msgs(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_owned()).collect()
    }
    fn day(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn a_version_names_its_own_channel() {
        assert_eq!(v("0.2.0").channel(), Channel::Stable);
        assert_eq!(v("0.2.1").channel(), Channel::Stable);
        assert_eq!(v("0.2.0-pre.1").channel(), Channel::Preview);
        assert_eq!(v("0.2.0-pre").channel(), Channel::Preview);
        assert_eq!(v("0.2.0-nightly").channel(), Channel::Nightly);
        assert_eq!(v("0.2.0-nightly.20260829").channel(), Channel::Nightly);
    }

    #[test]
    fn one_branch_serves_every_release_of_a_minor() {
        for version in ["0.2.0-pre.1", "0.2.0", "0.2.7"] {
            assert_eq!(v(version).release_branch(), "v0.2.x");
            assert_eq!(v(version).series(), "v0.2.x");
        }
    }

    #[test]
    fn a_tag_derives_its_own_channel_and_series() {
        let preview: Version = "v0.2.0-pre.1".parse().unwrap();
        assert_eq!(preview.channel(), Channel::Preview);
        let stable: Version = "v0.1.1".parse().unwrap();
        assert_eq!(stable.channel(), Channel::Stable);
        assert_eq!(stable.series(), "v0.1.x");
        assert_eq!(stable.tag(), "v0.1.1");
    }

    /// A tag has a `v`; a bare version has none. Each parser refuses the
    /// other's spelling, so a task cannot read one as the other by accident.
    #[test]
    fn a_tag_and_a_bare_version_are_parsed_apart() {
        assert!(Version::from_tag("0.1.1").is_err());
        assert!("0.1.1".parse::<Version>().is_err());
        assert!(Version::parse("v0.1.1").is_err());
        assert_eq!(Version::parse("0.1.1").unwrap(), Version::new(0, 1, 1));
    }

    #[test]
    fn the_target_strips_every_suffix() {
        assert_eq!(v("0.2.0-nightly.20260829").target(), Version::new(0, 2, 0));
        assert_eq!(v("0.2.0-pre.3").target(), Version::new(0, 2, 0));
    }

    /// Every transition reached through the one dispatch, so a planner
    /// cannot pair a transition with the wrong arithmetic.
    #[test]
    fn a_version_makes_each_transition() {
        let next = |from: &str, transition, commits: &[&str]| {
            v(from)
                .transition(transition, &msgs(commits))
                .unwrap()
                .to_string()
        };
        assert_eq!(
            next("0.1.0", Transition::Cut, &["feat: charts"]),
            "0.2.0-pre.1"
        );
        assert_eq!(next("0.2.0-pre.1", Transition::Advance, &[]), "0.2.0-pre.2");
        assert_eq!(next("0.2.0-pre.7", Transition::Promote, &[]), "0.2.0");
        assert_eq!(next("0.2.0", Transition::Patch, &[]), "0.2.1");
    }

    /// A resume reads the series' name, since the branch still declares the
    /// nightly version it was cut from; the version dispatch refuses it, so a
    /// planner cannot derive a resume from a declared version by accident.
    #[test]
    fn a_resume_takes_its_version_from_the_series_name() {
        assert_eq!(
            Version::from_series_branch("v0.3.x").unwrap(),
            v("0.3.0-pre.1")
        );
        assert_eq!(
            Version::from_series_branch("v12.0.x")
                .unwrap()
                .release_branch(),
            "v12.0.x"
        );
        for not_a_series in ["main", "v0.3", "0.3.x", "v0.x.x", "va.3.x"] {
            assert!(
                Version::from_series_branch(not_a_series).is_err(),
                "{not_a_series}"
            );
        }
        assert!(
            v("0.4.0-nightly")
                .transition(Transition::Resume, &[])
                .is_err()
        );
    }

    /// The commits decide what a cut is heading toward, not the version it
    /// is measured from.
    #[test]
    fn a_cut_is_sized_by_its_commits() {
        assert_eq!(
            v("0.1.0")
                .cut(&msgs(&["feat: charts", "fix: typo"]))
                .unwrap(),
            v("0.2.0-pre.1")
        );
        assert_eq!(
            v("0.1.0").cut(&msgs(&["fix: a bug"])).unwrap(),
            v("0.1.1-pre.1")
        );
        // Before any release, the first cut is measured from nothing.
        assert_eq!(
            v("0.0.0").cut(&msgs(&["feat: first"])).unwrap(),
            v("0.1.0-pre.1")
        );
    }

    #[test]
    fn advancing_a_preview_counts_up() {
        assert_eq!(v("0.2.0-pre.1").next_preview(), v("0.2.0-pre.2"));
        assert_eq!(v("0.2.0-pre.1").advance().unwrap(), v("0.2.0-pre.2"));
        // Numeric, not lexical: the tenth candidate must outrank the ninth.
        assert_eq!(v("0.2.0-pre.9").advance().unwrap(), v("0.2.0-pre.10"));
        assert!(v("0.2.0-pre.9") < v("0.2.0-pre.10"));
    }

    #[test]
    fn an_uncounted_preview_gains_a_counter() {
        assert_eq!(v("0.2.0-pre").advance().unwrap(), v("0.2.0-pre.1"));
    }

    /// Promotion keeps the branch; patching stays on it.
    #[test]
    fn promotion_and_patching_stay_on_the_branch() {
        let promoted = v("0.2.0-pre.7").promote().unwrap();
        assert_eq!(promoted, v("0.2.0"));
        assert_eq!(promoted.release_branch(), "v0.2.x");

        let patched = v("0.2.0").patch().unwrap();
        assert_eq!(patched, v("0.2.1"));
        assert_eq!(patched.release_branch(), "v0.2.x");
    }

    #[test]
    fn transitions_refuse_the_wrong_channel() {
        assert!(v("0.2.0").advance().is_err());
        assert!(v("0.2.0-nightly.20260829").advance().is_err());
        assert!(v("0.2.0").promote().is_err());
        assert!(v("0.2.0-pre.1").patch().is_err());
        assert!(v("0.2.0-pre.1").nightly_date().is_err());
    }

    /// Scenario _A date-named version_: the date is the whole identifier, and
    /// nothing rides along as build metadata — from whatever view of the
    /// target it is asked of.
    #[test]
    fn a_nightly_is_named_by_its_date() {
        let nightly = v("0.2.0").nightly(day(2026, 11, 9)).unwrap();
        assert_eq!(nightly.to_string(), "0.2.0-nightly.20261109");
        assert_eq!(nightly.tag(), "v0.2.0-nightly.20261109");
        assert!(nightly.build.is_empty());
        assert_eq!(nightly.channel(), Channel::Nightly);
        assert_eq!(
            v("0.3.0-nightly").nightly(day(2026, 11, 9)).unwrap(),
            v("0.3.0-nightly.20261109")
        );
        assert_eq!(nightly.nightly_date().unwrap(), day(2026, 11, 9));
    }

    /// Scenario _Dates order without a tie_: a later date is a greater
    /// version under semver alone, and `main`'s undated `nightly` sorts
    /// below every published one.
    #[test]
    fn dates_order_without_a_tie() {
        assert!(v("0.2.0-nightly.20261108") < v("0.2.0-nightly.20261109"));
        assert!(v("0.2.0-nightly.20261231") < v("0.2.0-nightly.20270101"));
        assert!(v("0.2.0-nightly") < v("0.2.0-nightly.20261108"));
        assert_ne!(
            v("0.2.0-nightly.20261108").cmp(&v("0.2.0-nightly.20261109")),
            std::cmp::Ordering::Equal
        );
    }

    /// Scenario _An earlier-grammar tag is refused_: the counted-and-stamped
    /// shape is not read as a nightly, and neither is any other dating.
    #[test]
    fn an_earlier_grammar_nightly_is_refused() {
        for text in [
            "0.1.0-nightly.2+2026.11.08",
            "0.1.0-nightly.20261108+2026.11.08",
            "0.2.0-nightly",
            "0.2.0-nightly.2026",
            "0.2.0-nightly.20261399",
            "0.2.0-nightly.20261108.1",
        ] {
            assert!(
                v(text).nightly_date().is_err(),
                "{text} was read as a nightly"
            );
            assert!(
                v(text).build_numbers().is_err(),
                "{text} yielded build numbers"
            );
        }
    }

    /// `main` names its channel the way every branch does — in its version.
    /// The suffix must sort below everything the line publishes and below
    /// the series it cuts, or the staircase breaks.
    #[test]
    fn main_targets_the_next_minor_as_nightly() {
        let next = v("0.2.0").next_main().unwrap();
        assert_eq!(next.to_string(), "0.3.0-nightly");
        assert_eq!(next.channel(), Channel::Nightly);
        assert!(next < v("0.3.0-nightly.20260829"));
        assert!(v("0.3.0-nightly.20260829") < v("0.3.0-pre.1"));
        assert!(v("0.3.0-pre.1") < v("0.3.0"));
    }

    /// Scenario _Build numbers come from the identifier_.
    #[test]
    fn build_numbers_come_from_the_identifier() {
        let (android, ios) = v("0.2.0-nightly.20260829").build_numbers().unwrap();
        assert_eq!((android.as_str(), ios.as_str()), ("20260829", "2026.08.29"));
    }

    /// Android's `versionCode` is one integer and must only ever climb.
    #[test]
    fn version_codes_increase_with_the_date() {
        let earlier = v("0.2.0-nightly.20260829").build_numbers().unwrap().0;
        let later = v("0.3.0-nightly.20260901").build_numbers().unwrap().0;
        assert!(earlier.parse::<u64>().unwrap() < later.parse::<u64>().unwrap());
        // ...even across a target bump, and never near Android's ceiling.
        assert!(later.parse::<u64>().unwrap() < 2_100_000_000);
    }

    fn numbers(text: &str) -> (String, String) {
        v(text).build_numbers().unwrap()
    }

    /// Scenario _A preview's build numbers_.
    #[test]
    fn a_preview_takes_its_counter() {
        assert_eq!(numbers("0.1.0-pre.3"), ("100003".into(), "3".into()));
    }

    /// Scenario _A stable's build numbers_.
    #[test]
    fn a_stable_takes_99() {
        assert_eq!(numbers("0.1.0"), ("100099".into(), "99".into()));
    }

    /// Scenario _Codes order as their versions_: a stable sits above its
    /// previews and below the next patch's first.
    #[test]
    fn codes_order_as_their_versions() {
        let ladder = [
            "0.1.0-pre.98",
            "0.1.0",
            "0.1.1-pre.1",
            "0.1.1",
            "0.2.0-pre.1",
        ];
        assert!(ladder.windows(2).all(|pair| v(pair[0]) < v(pair[1])));
        let codes: Vec<u64> = ladder
            .iter()
            .map(|text| numbers(text).0.parse().unwrap())
            .collect();
        assert_eq!(codes, [100_098, 100_099, 100_101, 100_199, 200_001]);
    }

    /// Scenario _The greatest version stays under Android's ceiling_.
    #[test]
    fn the_greatest_version_stays_under_the_ceiling() {
        let code: u64 = numbers("19.999.999").0.parse().unwrap();
        assert_eq!(code, 1_999_999_999);
        assert!(code < 2_100_000_000);
    }

    /// Scenario _A version with no room is refused_, naming the version.
    #[test]
    fn a_version_with_no_room_is_refused() {
        for text in [
            "0.1.0-pre.99",
            "0.1.0-pre.0",
            "0.1.0-pre",
            "0.1.0-rc.1",
            "0.1.0-pre.1.1",
            "0.1000.0",
            "0.1.1000",
            "20.0.0",
            "0.1.0+build.5",
        ] {
            let error = v(text).build_numbers().unwrap_err().to_string();
            assert!(error.contains(text), "{text}: {error}");
        }
    }
}
