// lakeup — Lake toolchain installer.  See README.md for the user-
// facing contract; this file wires up the CLI + component fetcher.
//
// Layout (under $LAKEUP_HOME, default $HOME/.lake):
//   bin/{lakec,house,lakeup}                 — active symlinks
//   lib/std                                  — active stdlib symlink
//   versions/{lakec,house,stdlib}/<ver>/...  — installed payloads
//   manifest.toml                            — which version is active
//
// Components are pulled from each upstream repo's GitHub Releases:
//   lakec  — morphqdd/lake-native-compiler  asset lakec-<ver>-linux-x86_64.tar.gz
//   house  — morphqdd/lake-house            asset house-<ver>-linux-x86_64.tar.gz
//   stdlib — morphqdd/lake-stdlib           asset stdlib-<ver>.tar.gz
//
// Channels:
//   stable — latest GitHub release tag (skips prereleases).
//   dev    — placeholder for HEAD-on-branch builds; future work
//            requires CI artifacts from non-tagged commits.

mod component;
mod fetch;
mod fs_util;
mod install;
mod manifest;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "lakeup", version, about = "Lake toolchain installer")]
struct Cli {
    /// Override the install root (defaults to $HOME/.lake).
    #[arg(long, env = "LAKEUP_HOME")]
    home: Option<PathBuf>,

    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Install components (default: latest stable of lakec + house + stdlib).
    Install(InstallArgs),
    /// Re-fetch latest of every installed component.
    Update,
    /// Wipe the Lake toolchain root.
    Uninstall {
        /// Skip the confirmation prompt.
        #[arg(long)]
        yes: bool,
    },
    /// Show installed component versions.
    Version,
    /// Print the resolved path of `<bin>` (lakec / house / lakeup).
    Which { bin: String },
    /// Print the shell snippet that adds Lake to PATH + LAKE_PATH.
    Init {
        /// Shell flavour to emit: bash | zsh | fish | sh.
        #[arg(long, default_value = "sh")]
        shell: String,
    },
}

#[derive(clap::Args)]
struct InstallArgs {
    /// Channel: stable | dev.  Default stable.
    #[arg(long, default_value = "stable")]
    channel: String,
    /// Pin a specific lakec version (overrides --channel for this component).
    #[arg(long)]
    lakec: Option<String>,
    /// Pin a specific house version.
    #[arg(long)]
    house: Option<String>,
    /// Pin a specific stdlib version.
    #[arg(long)]
    stdlib: Option<String>,
    /// Re-install even if the resolved version is already active.
    #[arg(long)]
    force: bool,
}

fn home_dir(cli_home: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(h) = cli_home {
        return Ok(h);
    }
    let base = dirs::home_dir().context("could not locate $HOME")?;
    Ok(base.join(".lake"))
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let home = home_dir(cli.home)?;
    match cli.cmd {
        Cmd::Install(args) => install::run(&home, &args),
        Cmd::Update => install::update_all(&home),
        Cmd::Uninstall { yes } => install::uninstall(&home, yes),
        Cmd::Version => install::print_versions(&home),
        Cmd::Which { bin } => install::which(&home, &bin),
        Cmd::Init { shell } => install::init_script(&home, &shell),
    }
}
