// Tiny TOML-shaped manifest tracking which version of each
// component is active.  Hand-rolled writer/parser; we only need
// `component = "version"` pairs.

use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Default, Debug, Clone)]
pub struct Manifest {
    pub versions: BTreeMap<String, String>,
}

impl Manifest {
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw =
            fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        let mut versions = BTreeMap::new();
        for line in raw.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            // Expected: `key = "value"`
            let Some(eq) = line.find('=') else { continue };
            let key = line[..eq].trim().to_string();
            let val = line[eq + 1..].trim();
            let val = val.strip_prefix('"').unwrap_or(val);
            let val = val.strip_suffix('"').unwrap_or(val);
            versions.insert(key, val.to_string());
        }
        Ok(Self { versions })
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut out = String::new();
        out.push_str("# lakeup-managed; edit via `lakeup install` / `lakeup update`.\n");
        for (k, v) in &self.versions {
            out.push_str(&format!("{k} = \"{v}\"\n"));
        }
        fs::write(path, out).with_context(|| format!("write {}", path.display()))?;
        Ok(())
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.versions.insert(key.to_string(), value.to_string());
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.versions.get(key).map(|s| s.as_str())
    }
}
