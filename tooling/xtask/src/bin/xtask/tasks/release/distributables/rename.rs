// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Renames one platform's published and updater files out of the bundler's
//! nested output into the flat staged directory, or stages the store listing
//! `xfastlane prepare` rendered beside them. See
//! [`xtask::releases::distributables`]. Touches nothing outside the working
//! tree and resolves no credential.

use anyhow::Result;
use clap::Parser;
use std::path::Path;
use xtask::{Platform, release_groups, releases::distributables, workspace};

#[derive(Parser)]
#[command(group = clap::ArgGroup::new("what").required(true).args(["platform", "listing"]))]
pub struct Options {
    /// The platform whose build output this renames.
    #[arg(long, value_enum)]
    platform: Option<Platform>,

    /// Stage the rendered store listing under `release/listing/` instead.
    #[arg(long)]
    listing: bool,

    /// The release tag the files are named for. A build-only run has none:
    /// it passes the tag it would have published, or omits this to take
    /// `v` and the version the group file declares for the app.
    #[arg(long, conflicts_with = "listing")]
    tag: Option<String>,
}

pub fn run(args: Options) -> Result<()> {
    let root = Path::new(".");
    let staged = match args.platform {
        None => distributables::stage_listing(root)?,
        Some(platform) => {
            let tag = match args.tag {
                Some(tag) => tag,
                None => format!(
                    "v{}",
                    release_groups::load(&workspace::load()?)?.app_version()?
                ),
            };
            distributables::stage(platform, &tag, root)?
        }
    };
    for path in staged {
        println!("staged {}", path.display());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Options, clap::Error> {
        Options::try_parse_from(std::iter::once("rename").chain(args.iter().copied()))
    }

    #[test]
    fn exactly_one_of_a_platform_and_the_listing_is_staged() {
        assert!(parse(&["--platform", "macos"]).is_ok());
        assert!(parse(&["--listing"]).is_ok());
        assert!(parse(&[]).is_err());
        assert!(parse(&["--platform", "macos", "--listing"]).is_err());
    }
}
