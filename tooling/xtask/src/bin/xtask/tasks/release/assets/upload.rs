// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Uploads every frame, export, and capture under `distribution/fastlane/` to
//! the asset prefixes, keeping what the store already holds unless told to
//! replace it, and never deleting. A person's command: `cargo ci-task` has no
//! such subcommand. See [`xtask::releases::assets`].

use anyhow::{Context as _, Result};
use clap::Parser;
use xtask::{
    constants::FASTLANE_DIR,
    releases::{assets, store},
    workspace,
};

#[derive(Parser)]
pub struct Options {
    /// Overwrite an object the store already holds, as for a re-minted
    /// capture. A frame whose geometry changed takes a new name instead, so
    /// older trees keep rendering against the image they record.
    #[arg(long)]
    replace: bool,

    /// How long the derived store credential stays valid, in seconds.
    #[arg(long, default_value_t = store::DEFAULT_TTL_SECONDS)]
    ttl_seconds: u64,
}

pub fn run(args: Options) -> Result<()> {
    let fastlane = workspace::load()?
        .workspace_root
        .as_std_path()
        .join(FASTLANE_DIR);
    let candidates = assets::upload_candidates(&fastlane)?;
    let client = store::create_r2_client(store::Grant::AssetsWrite, args.ttl_seconds)?;

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("failed to build tokio runtime")?;

    let (mut written, mut kept) = (0, 0);
    for (path, key) in candidates {
        let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
        match runtime.block_on(assets::upload(&client, &key, bytes, args.replace))? {
            assets::Outcome::Written => {
                written += 1;
                println!("wrote {key}");
            }
            assets::Outcome::Kept => {
                kept += 1;
                println!("kept {key}: the store already holds it");
            }
        }
    }
    println!("{written} written, {kept} kept");
    Ok(())
}
