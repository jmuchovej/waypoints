// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `release undo --tag <v> --commit <sha>`: reverts the bump a withdrawn
//! release was minted from on its series, leaving the revert in the working
//! tree for the pull-request action and publishing its landing. A `-pre.1`
//! is reverted on its series like any preview, and the cut it may follow
//! stays. It deletes no tag and no branch: the workflow step deletes the
//! run's own tag. See [`xtask::releases::undo`].

use anyhow::{Context as _, Result};
use clap::Parser;
use std::fs;
use xtask::{
    releases::undo,
    templates,
    tools::{git, github},
    workspace,
};

#[derive(Parser)]
pub struct Options {
    /// The withdrawn release's tag.
    #[arg(long)]
    tag: String,

    /// The merge commit of the write that declared the tag's version.
    #[arg(long)]
    commit: String,
}

/// Where the pull request's body was written, for the pull-request action to
/// read.
#[derive(serde::Serialize)]
struct BodyPath {
    body_path: String,
}

pub fn run(args: Options) -> Result<()> {
    let root = workspace::load()?.workspace_root.into_std_path_buf();
    let undo = undo::plan(&root, &args.tag, &args.commit)?;

    git::check_out_latest(&undo.series)?;
    let paths = undo::revert(&root, &undo.commit)?;
    let landing = undo.landing(&paths);
    println!("reverted {} on {}", undo.version, undo.series);
    println!("  {}", landing.describe(&undo.series));
    github::set_outputs_if_available(&landing)?;
    publish_body(&templates::must("pull-request.undo", tera::Context::new()))
}

fn publish_body(text: &str) -> Result<()> {
    let path = std::env::temp_dir().join("release-undo-body.md");
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
    github::set_outputs_if_available(&BodyPath {
        body_path: path.to_string_lossy().into_owned(),
    })
}
