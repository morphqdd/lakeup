// Per-component metadata.  Adding a new component (e.g. lake-lsp)
// is a single entry in `ALL`; the install path is data-driven from
// here.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comp {
    Lakec,
    House,
    Stdlib,
}

pub struct Meta {
    pub comp: Comp,
    pub key: &'static str,
    /// GitHub repo as `owner/name`.
    pub repo: &'static str,
    /// Asset prefix; the full filename is `<prefix>-<ver>[-<plat>].tar.gz`.
    pub asset_prefix: &'static str,
    /// Whether the asset filename includes a `-linux-x86_64` suffix.
    pub platform_specific: bool,
    /// Binaries this component ships under `bin/`.  Empty for pure
    /// source components (stdlib).
    pub bins: &'static [&'static str],
    /// Whether this component owns the `lib/std` symlink target.
    pub provides_stdlib: bool,
}

pub const LAKEC: Meta = Meta {
    comp: Comp::Lakec,
    key: "lakec",
    repo: "morphqdd/lake-native-compiler",
    asset_prefix: "lakec",
    platform_specific: true,
    bins: &["lakec"],
    provides_stdlib: false,
};

pub const HOUSE: Meta = Meta {
    comp: Comp::House,
    key: "house",
    repo: "morphqdd/lake-house",
    asset_prefix: "house",
    platform_specific: true,
    bins: &["house"],
    provides_stdlib: false,
};

pub const STDLIB: Meta = Meta {
    comp: Comp::Stdlib,
    key: "stdlib",
    repo: "morphqdd/lake-stdlib",
    asset_prefix: "stdlib",
    platform_specific: false,
    bins: &[],
    provides_stdlib: true,
};

pub const ALL: &[&Meta] = &[&LAKEC, &HOUSE, &STDLIB];

impl fmt::Display for Comp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Comp::Lakec => "lakec",
            Comp::House => "house",
            Comp::Stdlib => "stdlib",
        })
    }
}

pub fn by_key(key: &str) -> Option<&'static Meta> {
    ALL.iter().copied().find(|m| m.key == key)
}
