# lakeup

Toolchain installer for the [Lake] language — same role as
[rustup] for Rust.  Fetches pre-built component binaries from
each repo's GitHub Releases.

## Install

```bash
curl -sSL https://raw.githubusercontent.com/morphqdd/lakeup/master/install.sh | sh
```

Drops `lakeup` into `~/.lake/bin/` and patches your shell rc to
add it to `PATH`.  Then:

```bash
lakeup install        # latest stable of lakec + house + stdlib
lakec --version       # smoke
```

## Components

| Name | Repo | What |
|------|------|------|
| `lakec` | [lake-native-compiler] | Native compiler binary (bundles `lake-frontend`) |
| `house` | [lake-house] | Project + build CLI |
| `stdlib` | [lake-stdlib] | `std/*.lake` source tree (loaded via `LAKE_PATH`) |

## Commands

- `lakeup install [--channel stable|dev] [--lakec <ver>] [--house <ver>] [--stdlib <ver>]`
- `lakeup update` — re-fetch latest of each installed component
- `lakeup uninstall` — wipe `~/.lake/`
- `lakeup version` — print active versions
- `lakeup which <bin>` — print resolved path
- `lakeup self-update` — refresh `lakeup` itself

## Layout

```
~/.lake/
├── bin/
│   ├── lakec       -> versions/lakec/<ver>/lakec
│   ├── house       -> versions/house/<ver>/house
│   └── lakeup
├── lib/
│   └── std         -> versions/stdlib/<ver>/std
├── versions/
│   ├── lakec/<ver>/
│   ├── house/<ver>/
│   └── stdlib/<ver>/
└── manifest.toml
```

[Lake]: https://github.com/morphqdd/lake-native-compiler
[rustup]: https://rustup.rs
[lake-native-compiler]: https://github.com/morphqdd/lake-native-compiler
[lake-house]: https://github.com/morphqdd/lake-house
[lake-stdlib]: https://github.com/morphqdd/lake-stdlib
