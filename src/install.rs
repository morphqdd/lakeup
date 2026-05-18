// Subcommand bodies for install / update / uninstall / version /
// which / init.  Glues the GitHub fetcher to the on-disk layout.

use anyhow::{anyhow, bail, Context, Result};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::component::{self, Comp, Meta};
use crate::fetch;
use crate::fs_util;
use crate::manifest::Manifest;
use crate::InstallArgs;

pub fn run(home: &Path, args: &InstallArgs) -> Result<()> {
    if args.channel == "dev" {
        // dev = HEAD-on-branch builds.  Requires CI to publish
        // per-commit artifacts; out of scope for the MVP.
        bail!("channel `dev` not implemented yet — use `stable`");
    } else if args.channel != "stable" {
        bail!("unknown channel `{}` (expected stable | dev)", args.channel);
    }

    let mut manifest = Manifest::load(&manifest_path(home))?;

    for meta in component::ALL {
        let pin = match meta.comp {
            Comp::Lakec => args.lakec.as_deref(),
            Comp::House => args.house.as_deref(),
            Comp::Stdlib => args.stdlib.as_deref(),
        };
        install_one(home, meta, pin, args.force, &mut manifest)?;
    }

    manifest.save(&manifest_path(home))?;
    println!("\nlakeup: install complete.");
    println!("Run `lakeup init` and add the snippet to your shell rc to wire up PATH + LAKE_PATH.");
    Ok(())
}

pub fn update_all(home: &Path) -> Result<()> {
    let mut manifest = Manifest::load(&manifest_path(home))?;
    let mut any = false;
    for meta in component::ALL {
        if manifest.get(meta.key).is_some() {
            any = true;
            install_one(home, meta, None, false, &mut manifest)?;
        }
    }
    if !any {
        bail!("nothing installed — run `lakeup install` first");
    }
    manifest.save(&manifest_path(home))?;
    Ok(())
}

pub fn uninstall(home: &Path, yes: bool) -> Result<()> {
    if !home.exists() {
        println!("lakeup: {} does not exist; nothing to do", home.display());
        return Ok(());
    }
    if !yes {
        print!(
            "lakeup: about to remove {}.  Continue? [y/N] ",
            home.display()
        );
        io::stdout().flush().ok();
        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;
        if !matches!(answer.trim(), "y" | "Y" | "yes") {
            println!("aborted.");
            return Ok(());
        }
    }
    fs::remove_dir_all(home).with_context(|| format!("rm -rf {}", home.display()))?;
    println!("lakeup: removed {}", home.display());
    Ok(())
}

pub fn print_versions(home: &Path) -> Result<()> {
    let manifest = Manifest::load(&manifest_path(home))?;
    if manifest.versions.is_empty() {
        println!("(nothing installed; run `lakeup install`)");
        return Ok(());
    }
    println!("lakeup {} — toolchain root: {}", env!("CARGO_PKG_VERSION"), home.display());
    for meta in component::ALL {
        match manifest.get(meta.key) {
            Some(v) => println!("  {:<8} {}", meta.key, v),
            None => println!("  {:<8} (not installed)", meta.key),
        }
    }
    Ok(())
}

pub fn which(home: &Path, bin: &str) -> Result<()> {
    let path = home.join("bin").join(bin);
    if !path.exists() {
        bail!("`{}` not installed under {}", bin, home.display());
    }
    println!("{}", path.display());
    Ok(())
}

pub fn init_script(home: &Path, shell: &str) -> Result<()> {
    let bin = home.join("bin");
    // LAKE_PATH points at the *parent* of std/ — the loader resolves
    // `+std.io.{...}` as `$LAKE_PATH/std/io.lake`.
    let lib = home.join("lib");
    match shell {
        "fish" => {
            println!("# lakeup — paste into ~/.config/fish/conf.d/lake.fish");
            println!("set -gx PATH {} $PATH", bin.display());
            println!("set -gx LAKE_PATH {}", lib.display());
        }
        "bash" | "zsh" | "sh" => {
            println!("# lakeup — paste into ~/.bashrc, ~/.zshrc, or ~/.profile");
            println!("export PATH=\"{}:$PATH\"", bin.display());
            println!("export LAKE_PATH=\"{}\"", lib.display());
        }
        other => bail!("unknown shell `{other}` (try bash | zsh | fish | sh)"),
    }
    Ok(())
}

fn install_one(
    home: &Path,
    meta: &Meta,
    pin: Option<&str>,
    force: bool,
    manifest: &mut Manifest,
) -> Result<()> {
    let release = match pin {
        Some(tag) => fetch::release_by_tag(meta, tag)?,
        None => fetch::latest_stable(meta)?,
    };
    let version = fetch::normalise_version(&release.tag_name);

    if !force && manifest.get(meta.key) == Some(version.as_str()) {
        // Already active — make sure the symlinks are intact.
        wire_symlinks(home, meta, &version)?;
        println!("lakeup: {} {} already installed", meta.key, version);
        return Ok(());
    }

    let asset_name = fetch::asset_name(meta, &version);
    let asset = fetch::pick_asset(&release, &asset_name)?;
    println!("lakeup: fetch {} {} ({})", meta.key, version, asset.name);
    let bytes = fetch::download(asset)?;

    let dest = home
        .join("versions")
        .join(meta.key)
        .join(&version);
    fs_util::extract_targz(&bytes, &dest)?;
    println!("lakeup: extracted to {}", dest.display());

    wire_symlinks(home, meta, &version)?;
    manifest.set(meta.key, &version);
    Ok(())
}

/// (Re)point bin/lib symlinks to the resolved version directory.
fn wire_symlinks(home: &Path, meta: &Meta, version: &str) -> Result<()> {
    let ver_dir = home
        .join("versions")
        .join(meta.key)
        .join(version);

    for bin in meta.bins {
        let target = bin_payload_path(&ver_dir, bin)
            .ok_or_else(|| anyhow!("could not locate `{bin}` under {}", ver_dir.display()))?;
        // Mark executable in case the tar didn't preserve mode bits.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perm = fs::metadata(&target)?.permissions();
            perm.set_mode(perm.mode() | 0o111);
            fs::set_permissions(&target, perm)?;
        }
        let link = home.join("bin").join(bin);
        fs_util::replace_symlink(&target, &link)?;
    }

    if meta.provides_stdlib {
        let std_target = stdlib_payload_path(&ver_dir)
            .ok_or_else(|| anyhow!("could not locate `std/` under {}", ver_dir.display()))?;
        let link = home.join("lib").join("std");
        fs_util::replace_symlink(&std_target, &link)?;
    }
    Ok(())
}

/// Find `<bin>` inside an extracted component dir.  Releases ship
/// either as flat `lakec` or wrapped in a single top-level dir; we
/// try both layouts.
fn bin_payload_path(ver_dir: &Path, bin: &str) -> Option<PathBuf> {
    let flat = ver_dir.join(bin);
    if flat.exists() {
        return Some(flat);
    }
    for entry in fs::read_dir(ver_dir).ok()?.flatten() {
        let p = entry.path();
        let candidate = p.join(bin);
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

/// Mirror of `bin_payload_path` for the stdlib `std/` directory.
fn stdlib_payload_path(ver_dir: &Path) -> Option<PathBuf> {
    let flat = ver_dir.join("std");
    if flat.exists() {
        return Some(flat);
    }
    for entry in fs::read_dir(ver_dir).ok()?.flatten() {
        let p = entry.path();
        let candidate = p.join("std");
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

fn manifest_path(home: &Path) -> PathBuf {
    home.join("manifest.toml")
}
