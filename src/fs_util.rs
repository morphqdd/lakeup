// Small filesystem helpers: extract a tar.gz into a directory and
// (re)point a symlink atomically.

use anyhow::{Context, Result};
use std::fs;
use std::io::Read;
use std::os::unix::fs as unix_fs;
use std::path::Path;

pub fn extract_targz(bytes: &[u8], dest: &Path) -> Result<()> {
    if dest.exists() {
        fs::remove_dir_all(dest).with_context(|| format!("rm -rf {}", dest.display()))?;
    }
    fs::create_dir_all(dest).with_context(|| format!("mkdir {}", dest.display()))?;
    let gz = flate2::read::GzDecoder::new(bytes);
    let mut ar = tar::Archive::new(gz);
    ar.unpack(dest).with_context(|| format!("untar into {}", dest.display()))?;
    Ok(())
}

/// Atomically (within a single filesystem) point `link` at `target`.
/// Removes any existing file / symlink at `link` first.
pub fn replace_symlink(target: &Path, link: &Path) -> Result<()> {
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("mkdir {}", parent.display()))?;
    }
    let tmp = link.with_extension("lakeup-tmp");
    if tmp.exists() {
        let _ = fs::remove_file(&tmp);
    }
    unix_fs::symlink(target, &tmp)
        .with_context(|| format!("symlink {} -> {}", tmp.display(), target.display()))?;
    fs::rename(&tmp, link)
        .with_context(|| format!("rename {} -> {}", tmp.display(), link.display()))?;
    Ok(())
}

#[allow(dead_code)]
pub fn read_to_string(path: &Path) -> Result<String> {
    let mut s = String::new();
    fs::File::open(path)
        .with_context(|| format!("open {}", path.display()))?
        .read_to_string(&mut s)?;
    Ok(s)
}
