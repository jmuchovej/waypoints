// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Fetches the frames and captures the store listing's render reads into
//! `distribution/fastlane/`, under a read-only grant on the asset prefixes. See
//! [`xtask::releases::assets`].

use anyhow::{Context as _, Result};
use clap::Parser;
use xtask::{
    constants::FASTLANE_DIR,
    releases::{assets, store},
    workspace,
};

#[derive(Parser)]
pub struct Options {
    /// How long the derived store credential stays valid, in seconds.
    #[arg(long, default_value_t = store::DEFAULT_TTL_SECONDS)]
    ttl_seconds: u64,
}

pub fn run(args: Options) -> Result<()> {
    let fastlane = workspace::load()?
        .workspace_root
        .as_std_path()
        .join(FASTLANE_DIR);
    let client = store::create_r2_client(store::Grant::AssetsRead, args.ttl_seconds)?;

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("failed to build tokio runtime")?;

    for key in runtime.block_on(assets::fetch(&client, &fastlane))? {
        println!("fetched {key}");
    }
    Ok(())
}
