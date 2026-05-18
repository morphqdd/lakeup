// GitHub Releases lookup + asset download.
//
// `resolve_version`: queries the `releases/latest` endpoint and
// returns the tag name (with any leading `v` stripped) plus the
// asset map.  `download` streams the asset bytes into memory; the
// largest payload today is `lakec` (~30 MB) so we keep it simple.

use anyhow::{anyhow, bail, Context, Result};
use serde::Deserialize;

use crate::component::Meta;

#[derive(Deserialize, Debug)]
pub struct Release {
    pub tag_name: String,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub assets: Vec<Asset>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Asset {
    pub name: String,
    pub browser_download_url: String,
}

const PLATFORM: &str = "linux-x86_64";
const UA: &str = concat!("lakeup/", env!("CARGO_PKG_VERSION"));

pub fn latest_stable(meta: &Meta) -> Result<Release> {
    let url = format!("https://api.github.com/repos/{}/releases/latest", meta.repo);
    let body: Release = http_get_json(&url)
        .with_context(|| format!("GET {url}"))?;
    if body.prerelease {
        bail!("repo {}: latest release is marked prerelease", meta.repo);
    }
    Ok(body)
}

pub fn release_by_tag(meta: &Meta, tag: &str) -> Result<Release> {
    let url = format!(
        "https://api.github.com/repos/{}/releases/tags/{}",
        meta.repo, tag
    );
    let body: Release = http_get_json(&url).with_context(|| format!("GET {url}"))?;
    Ok(body)
}

/// Strip the leading `v` from a release tag so version comparisons
/// don't trip on the prefix (`v0.1.0` -> `0.1.0`).  Tags without
/// the prefix pass through unchanged.
pub fn normalise_version(tag: &str) -> String {
    tag.strip_prefix('v').unwrap_or(tag).to_string()
}

pub fn asset_name(meta: &Meta, version: &str) -> String {
    if meta.platform_specific {
        format!("{}-{}-{}.tar.gz", meta.asset_prefix, version, PLATFORM)
    } else {
        format!("{}-{}.tar.gz", meta.asset_prefix, version)
    }
}

pub fn pick_asset<'a>(release: &'a Release, name: &str) -> Result<&'a Asset> {
    release
        .assets
        .iter()
        .find(|a| a.name == name)
        .ok_or_else(|| {
            anyhow!(
                "release {} has no asset `{}` (have: {})",
                release.tag_name,
                name,
                release
                    .assets
                    .iter()
                    .map(|a| a.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
}

pub fn download(asset: &Asset) -> Result<Vec<u8>> {
    let mut resp = ureq::get(&asset.browser_download_url)
        .header("User-Agent", UA)
        .call()
        .with_context(|| format!("GET {}", asset.browser_download_url))?;
    let mut buf = Vec::new();
    use std::io::Read;
    resp.body_mut().as_reader().read_to_end(&mut buf)?;
    Ok(buf)
}

fn http_get_json<T: serde::de::DeserializeOwned>(url: &str) -> Result<T> {
    let mut resp = ureq::get(url)
        .header("User-Agent", UA)
        .header("Accept", "application/vnd.github+json")
        .call()?;
    let val: T = resp.body_mut().read_json()?;
    Ok(val)
}
