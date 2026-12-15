// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// This file is part of Waypoints.
//
// Waypoints is free software: you can redistribute it and/or modify it
// under the terms of the GNU Affero General Public License as published
// by the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// Waypoints is distributed in the hope that it will be useful, but
// WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU
// Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public
// License along with Waypoints. If not, see <https://www.gnu.org/licenses/>.
//
// Additional permission under GNU AGPL version 3 section 7: this Program
// may be conveyed through application stores on the terms set out in
// docs/licensing/COPYING.exceptions.

//! `cargo xtask` — the CLI over the `xtask` library.
//!
//! The tree under `tasks/` is the command line: one file per task, grouped by
//! verb, each a clap argument struct and a `run` that parses, orchestrates
//! the library, and prints. Logic worth testing lives in the library, where
//! every task can share it.
//!
//! `release` is the pipeline, `check` the pull-request checks, `generate` what
//! `check-generated` holds to its source, `dev` the browser-dev server, `ls`
//! the listings the recipes read, and `test-plan` the one query the hooks and
//! the test jobs read.

#![allow(clippy::disallowed_macros)]

use anyhow::Result;
use clap::{Parser, Subcommand};

mod tasks {
    #[cfg(feature = "local-dev")]
    pub mod demo_territory;
    pub mod test_plan;

    /// The pipeline: planning, distributing, publishing, and landing.
    pub mod release {
        /// The store listing's inputs, kept in the releases bucket.
        pub mod assets {
            pub mod fetch;
            #[cfg(feature = "local-dev")]
            pub mod upload;
        }
        pub mod bump;
        /// What a run does to what it distributes.
        pub mod distributables {
            pub mod commit;
            pub mod rename;
            pub mod upload;
            pub mod withdraw;
        }
        pub mod describe;
        pub mod merge;
        pub mod open_series;
        pub mod record;
        pub mod tag;
        pub mod undo;
    }

    /// The checks a pull request must pass.
    pub mod check {
        pub mod licenses;
        pub mod semver;
        pub mod version_integrity;
    }

    /// What is generated into the tree, and held to its source.
    pub mod generate {
        pub mod bindings;
        #[cfg(feature = "local-dev")]
        pub mod icons;
        pub mod notices;
        pub mod schemas;
        pub mod versions;
        pub mod workflows;
    }

    #[cfg(feature = "local-dev")]
    pub mod dev;

    /// The package manifests under `distribution/`, rendered from a release manifest.
    pub mod dist;

    /// What the tree carries that is generated rather than written.
    pub mod ls {
        pub mod managed;
    }
}

#[derive(Parser)]
// Without `local-dev` the binary is the one `cargo ci-task` runs, so it says so;
// `bin_name` because clap otherwise prints argv[0] in the usage line.
#[cfg_attr(
    feature = "local-dev",
    command(name = "cargo xtask", bin_name = "cargo xtask")
)]
#[cfg_attr(
    not(feature = "local-dev"),
    command(name = "cargo ci-task", bin_name = "cargo ci-task")
)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Prints the nextest filterset a CI run should use.
    TestPlan(tasks::test_plan::Options),
    /// The release pipeline: planning, staging, publishing, and landing.
    #[command(subcommand)]
    Release(Release),
    /// The checks a pull request must pass.
    #[command(subcommand)]
    Check(Check),
    /// What is generated into the tree, and held to its source.
    #[command(subcommand)]
    Generate(Generate),
    /// Serves the Waypoints web UI's HTTP backend, so the app runs in a plain browser.
    #[cfg(feature = "local-dev")]
    Dev(tasks::dev::Options),
    /// Writes the demo app-data directory store screenshots are captured against.
    #[cfg(feature = "local-dev")]
    DemoTerritory(tasks::demo_territory::Options),
    /// Renders package manifests from a release manifest, and refuses stamped ones.
    Dist(tasks::dist::Options),
    /// Lists what the tree carries that is generated rather than written.
    #[command(subcommand, name = "ls")]
    List(List),
}

#[derive(Subcommand)]
enum Release {
    /// The store listing's frames and captures, kept in the releases bucket.
    #[command(subcommand)]
    Assets(Assets),
    /// Plans a channel's or a library group's next release, inferring the transition from the open series.
    Bump(tasks::release::bump::Options),
    /// Reads a tag, or a tree, into the version, channel, flavor, and store build codes a build stamps.
    Describe(tasks::release::describe::Options),
    /// What a run does to what it distributes: rename, upload, commit the manifest, withdraw.
    #[command(subcommand)]
    Distributables(Distributables),
    /// Records a published tag in the release index, for its pull request to land.
    Record(tasks::release::record::Options),
    /// Lands a bot's pull request: has GitHub merge it and, unless told not to, waits for the merge.
    Merge(tasks::release::merge::Options),
    /// Tags a merge commit with the app's tag, or every library tag a cut minted.
    Tag(tasks::release::tag::Options),
    /// Opens a cut's series at its main pull request's merge commit.
    OpenSeries(tasks::release::open_series::Options),
    /// Reverts the bump a withdrawn release was minted from, for the pull-request action to land.
    Undo(tasks::release::undo::Options),
}

#[derive(Subcommand)]
enum Assets {
    /// Fetches the frames and captures the listing's render reads into `distribution/fastlane/`.
    Fetch(tasks::release::assets::fetch::Options),
    /// Uploads every frame, export, and capture under `distribution/fastlane/`, keeping what the store holds.
    #[cfg(feature = "local-dev")]
    Upload(tasks::release::assets::upload::Options),
}

#[derive(Subcommand)]
enum Distributables {
    /// Renames one platform's published and updater files into `release/` under their store keys.
    Rename(tasks::release::distributables::rename::Options),
    /// Uploads the renamed files to the releases bucket.
    Upload(tasks::release::distributables::upload::Options),
    /// Commits the channel's manifest once every required target has uploaded.
    Commit(tasks::release::distributables::commit::Options),
    /// Best-effort deletes the objects a shortfall run uploaded.
    Withdraw(tasks::release::distributables::withdraw::Options),
}

#[derive(Subcommand)]
enum Check {
    /// Holds the tree to the licensing policy.
    Licenses(tasks::check::licenses::Options),
    /// Measures each touched library group's stable surface against its last tag.
    Semver(tasks::check::semver::Options),
    /// Checks what a pull request claims about versions.
    VersionIntegrity(tasks::check::version_integrity::Options),
}

#[derive(Subcommand)]
enum Generate {
    /// Regenerates every checked-in GitHub Actions workflow, and the checks OpenTofu requires of them.
    Workflows(tasks::generate::workflows::Options),
    /// Regenerates the TypeScript bindings from the Rust data model.
    Bindings(tasks::generate::bindings::Options),
    /// Regenerates every app icon from the authored artwork in `src-tauri/res/`.
    #[cfg(feature = "local-dev")]
    Icons(tasks::generate::icons::Options),
    /// Regenerates the third-party notices from the registry and the lockfiles.
    Notices(tasks::generate::notices::Options),
    /// Regenerates the group file's JSON Schema from the types it is derived from.
    Schemas(tasks::generate::schemas::Options),
    /// Writes every group's declared version into its member manifests and lockfile entries.
    Versions(tasks::generate::versions::Options),
}

#[derive(Subcommand)]
enum List {
    /// Every generated path the tree carries, one per line: the ledger's outputs, then devenv's files.
    Managed(tasks::ls::managed::Options),
}

fn main() -> Result<()> {
    use tasks::{check, generate, ls, release};

    match Args::parse().command {
        Command::TestPlan(args) => tasks::test_plan::run(args),
        Command::Release(command) => match command {
            Release::Assets(command) => match command {
                Assets::Fetch(args) => release::assets::fetch::run(args),
                #[cfg(feature = "local-dev")]
                Assets::Upload(args) => release::assets::upload::run(args),
            },
            Release::Bump(args) => release::bump::run(args),
            Release::Describe(args) => release::describe::run(args),
            Release::Distributables(command) => match command {
                Distributables::Rename(args) => release::distributables::rename::run(args),
                Distributables::Upload(args) => release::distributables::upload::run(args),
                Distributables::Commit(args) => release::distributables::commit::run(args),
                Distributables::Withdraw(args) => release::distributables::withdraw::run(args),
            },
            Release::Record(args) => release::record::run(args),
            Release::Merge(args) => release::merge::run(args),
            Release::Tag(args) => release::tag::run(args),
            Release::OpenSeries(args) => release::open_series::run(args),
            Release::Undo(args) => release::undo::run(args),
        },
        Command::Check(command) => match command {
            Check::Licenses(args) => check::licenses::run(args),
            Check::Semver(args) => check::semver::run(args),
            Check::VersionIntegrity(args) => check::version_integrity::run(args),
        },
        Command::Generate(command) => match command {
            Generate::Workflows(args) => generate::workflows::run(args),
            Generate::Bindings(args) => generate::bindings::run(args),
            #[cfg(feature = "local-dev")]
            Generate::Icons(args) => generate::icons::run(args),
            Generate::Notices(args) => generate::notices::run(args),
            Generate::Schemas(args) => generate::schemas::run(args),
            Generate::Versions(args) => generate::versions::run(args),
        },
        #[cfg(feature = "local-dev")]
        Command::Dev(args) => tasks::dev::run(args),
        #[cfg(feature = "local-dev")]
        Command::DemoTerritory(args) => tasks::demo_territory::run(args),
        Command::Dist(args) => tasks::dist::run(args),
        Command::List(List::Managed(args)) => ls::managed::run(args),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory as _;

    /// A run reads the listing's inputs; only a workstation build writes them.
    #[test]
    fn only_a_local_build_uploads_the_listing_s_inputs() {
        let command = Args::command();
        let assets = command
            .find_subcommand("release")
            .and_then(|release| release.find_subcommand("assets"))
            .expect("`release assets` exists in every build");
        assert!(assets.find_subcommand("fetch").is_some());
        assert_eq!(
            assets.find_subcommand("upload").is_some(),
            cfg!(feature = "local-dev")
        );
    }
}
