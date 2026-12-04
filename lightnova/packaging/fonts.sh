# shellcheck shell=bash
# Font setup for local packaging; sourced after packaging/env.sh.
prepare_fonts() {
  local font_dir="${NOVA_FONTS_DIR:-$ROOT/../nova-fonts}"
  # Relative overrides are documented relative to the workspace, regardless of the caller's cwd.
  case "$font_dir" in
    /*) ;;
    *) font_dir="$ROOT/$font_dir" ;;
  esac

  if [ -z "${NOVA_FONTS_DIR:-}" ] && [ ! -e "$font_dir" ]; then
    # Same revision as release.yml. Never update or reset an existing checkout.
    local revision=3d9ab3a132ed0eff457e424226a435a901da30d3
    echo "==> downloading nova-fonts ($revision) to $font_dir"
    if ! git clone --no-checkout https://github.com/Gorgogito/NovaApps "$font_dir" ||
       ! git -C "$font_dir" checkout --detach "$revision"; then
      echo "error: could not prepare nova-fonts; provide a complete checkout with NOVA_FONTS_DIR" >&2
      return 1
    fi
  fi

  if [ ! -f "$font_dir/fonts/manifest.txt" ]; then
    echo "error: missing $font_dir/fonts/manifest.txt; set NOVA_FONTS_DIR to a complete nova-fonts checkout" >&2
    return 1
  fi
  NOVA_FONTS_DIR="$(cd "$font_dir" && pwd)" || return 1
  export NOVA_FONTS_DIR
  # Fail the build if required faces are missing, rather than ship empty glyph boxes.
  export NOVA_FONTS_REQUIRED=1
  echo "==> embedding fonts from $NOVA_FONTS_DIR"
}
