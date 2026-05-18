#!/usr/bin/env sh
# lakeup bootstrap installer — fetches the lakeup binary, drops it
# at $HOME/.lake/bin/lakeup, and (optionally) wires it into the
# user's shell rc.  After this, `lakeup install` pulls the actual
# toolchain components.
#
#   curl -sSL https://raw.githubusercontent.com/morphqdd/lakeup/master/install.sh | sh
#   curl -sSL https://raw.githubusercontent.com/morphqdd/lakeup/master/install.sh | sh -s -- --no-shell

set -eu

REPO="morphqdd/lakeup"
LAKE_HOME="${LAKEUP_HOME:-$HOME/.lake}"
PATCH_SHELL=1
VERSION=""

while [ $# -gt 0 ]; do
  case "$1" in
    --no-shell)   PATCH_SHELL=0 ;;
    --version=*)  VERSION="${1#--version=}" ;;
    --version)    shift; VERSION="$1" ;;
    *)            echo "unknown option: $1" >&2; exit 2 ;;
  esac
  shift
done

uname_s="$(uname -s)"
uname_m="$(uname -m)"
case "$uname_s" in
  Linux) plat=linux ;;
  *) echo "lakeup: only linux is supported today (saw $uname_s)" >&2; exit 1 ;;
esac
case "$uname_m" in
  x86_64|amd64) arch=x86_64 ;;
  *) echo "lakeup: only x86_64 is supported today (saw $uname_m)" >&2; exit 1 ;;
esac

if [ -z "$VERSION" ]; then
  VERSION="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" \
    | grep -m1 '"tag_name":' | sed -E 's/.*"v?([^"]+)".*/\1/')"
  if [ -z "$VERSION" ]; then
    echo "lakeup: could not resolve latest release tag" >&2
    exit 1
  fi
fi

ASSET="lakeup-${VERSION}-${plat}-${arch}.tar.gz"
URL="https://github.com/${REPO}/releases/download/v${VERSION}/${ASSET}"

mkdir -p "${LAKE_HOME}/bin"
tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

echo "lakeup: fetching ${ASSET}"
curl -fSL --progress-bar -o "${tmpdir}/${ASSET}" "${URL}"
tar -xzf "${tmpdir}/${ASSET}" -C "${tmpdir}"
install -m 0755 "${tmpdir}/lakeup" "${LAKE_HOME}/bin/lakeup"
echo "lakeup: installed ${LAKE_HOME}/bin/lakeup"

if [ "$PATCH_SHELL" -eq 1 ]; then
  snippet_bash="export PATH=\"${LAKE_HOME}/bin:\$PATH\"
export LAKE_PATH=\"${LAKE_HOME}/lib/std\""
  for rc in "$HOME/.bashrc" "$HOME/.zshrc" "$HOME/.profile"; do
    [ -f "$rc" ] || continue
    if ! grep -q "${LAKE_HOME}/bin" "$rc"; then
      printf '\n# lakeup\n%s\n' "$snippet_bash" >> "$rc"
      echo "lakeup: patched $rc"
    fi
  done
  fish_rc="$HOME/.config/fish/conf.d/lake.fish"
  if [ -d "$HOME/.config/fish" ] && [ ! -f "$fish_rc" ]; then
    mkdir -p "$(dirname "$fish_rc")"
    printf 'set -gx PATH %s/bin $PATH\nset -gx LAKE_PATH %s/lib/std\n' \
      "${LAKE_HOME}" "${LAKE_HOME}" > "$fish_rc"
    echo "lakeup: wrote $fish_rc"
  fi
fi

cat <<EOF

lakeup is installed.  Reopen your shell or run:
  export PATH="${LAKE_HOME}/bin:\$PATH"

Then:
  lakeup install      # pull lakec + house + stdlib (latest stable)
  lakec --version
EOF
