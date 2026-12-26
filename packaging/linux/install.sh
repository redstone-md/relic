#!/usr/bin/env bash
# Installs the Relic launcher for the current user, on any Linux:
#
#   curl -fsSL https://github.com/redstone-md/relic/releases/latest/download/install.sh | bash
#
# Nothing here needs root. The launcher goes to ~/.local/bin, where it can
# update itself. Worlds and settings live in ~/.local/share/Relic and stay
# there when the launcher is removed.
#
#   bash install.sh --uninstall
#   RELIC_VERSION=v0.1.0 bash install.sh      a release other than the latest
set -euo pipefail

repo=${RELIC_REPO:-redstone-md/relic}
bin_dir=$HOME/.local/bin
share=${XDG_DATA_HOME:-$HOME/.local/share}
bin=$bin_dir/relic-launcher
icon=$share/icons/hicolor/scalable/apps/relic-launcher.svg
entry=$share/applications/relic-launcher.desktop

die() {
  echo "relic: $*" >&2
  exit 1
}

refresh_menu() {
  if command -v update-desktop-database >/dev/null; then
    update-desktop-database -q "$share/applications" || true
  fi
}

uninstall() {
  rm -f "$bin" "$icon" "$entry"
  refresh_menu
  echo "Relic is removed. Worlds and settings are still in $share/Relic."
}

install_launcher() {
  [ "$(uname -s)" = Linux ] || die "this installer is for Linux"
  [ "$(uname -m)" = x86_64 ] || die "there is no build for $(uname -m) yet"
  command -v curl >/dev/null || die "curl is needed"
  command -v sha256sum >/dev/null || die "sha256sum is needed"

  local from
  if [ -n "${RELIC_VERSION:-}" ]; then
    from=https://github.com/$repo/releases/download/$RELIC_VERSION
  else
    from=https://github.com/$repo/releases/latest/download
  fi
  # Overridden by the tests, which have no release to download.
  from=${RELIC_DOWNLOAD_URL:-$from}

  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  echo "Downloading Relic..."
  local file
  for file in relic-launcher-linux-x86_64 relic-launcher.desktop relic-launcher.svg SHA256SUMS; do
    curl -fsSL --retry 3 -o "$work/$file" "$from/$file" || die "could not download $file"
  done
  # Every file has to be listed: a missing line must not pass for a match.
  for file in relic-launcher-linux-x86_64 relic-launcher.desktop relic-launcher.svg; do
    grep -E "^[0-9a-f]{64} [ *]$file\$" "$work/SHA256SUMS" >"$work/sum" \
      || die "SHA256SUMS does not list $file"
    (cd "$work" && sha256sum --check --quiet sum) || die "$file arrived damaged"
  done

  mkdir -p "$bin_dir" "$(dirname "$icon")" "$(dirname "$entry")"
  # A new file moved into place, so a running launcher is not written over.
  install -m 755 "$work/relic-launcher-linux-x86_64" "$bin.new"
  mv -f "$bin.new" "$bin"
  install -m 644 "$work/relic-launcher.svg" "$icon"
  # The full path: ~/.local/bin is not on every desktop's PATH.
  sed "s|^Exec=.*|Exec=\"$bin\"|" "$work/relic-launcher.desktop" >"$entry"
  refresh_menu

  echo "Relic is in your applications menu, and at $bin"
  if ldd "$bin" 2>/dev/null | grep 'not found'; then
    echo "The libraries above are missing; install them with your package manager."
  fi
}

case "${1:-}" in
  --uninstall) uninstall ;;
  "") install_launcher ;;
  *) die "unknown option $1" ;;
esac
