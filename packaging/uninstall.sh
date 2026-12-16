#!/usr/bin/env bash
set -euo pipefail

APP_ID="io.github.gabors0.Instally"
PREFIX="${HOME}/.local"
DRY_RUN=0

usage() {
    cat <<EOF
Usage: $(basename "$0") [OPTIONS]

Uninstall a native (non-Flatpak) instally installation and its Linux desktop/MIME files.
To remove a Flatpak installation instead, run: flatpak uninstall ${APP_ID}

Options:
  --prefix <dir>    Installation prefix for the binary (default: \$HOME/.local)
  --dry-run         Print planned actions without modifying the system
  -h, --help        Show this help message and exit
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --prefix)
            if [[ $# -lt 2 || -z "$2" ]]; then
                echo "Error: --prefix requires a directory argument." >&2
                exit 1
            fi
            PREFIX="$2"
            shift 2
            ;;
        --prefix=*)
            PREFIX="${1#*=}"
            if [[ -z "${PREFIX}" ]]; then
                echo "Error: --prefix requires a non-empty directory argument." >&2
                exit 1
            fi
            shift
            ;;
        --dry-run)
            DRY_RUN=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "Error: Unknown option: $1" >&2
            echo "Run '$(basename "$0") --help' for usage." >&2
            exit 1
            ;;
    esac
done

# Normalize prefix trailing slash (preserve root '/').
if [[ "${PREFIX}" != "/" ]]; then
    PREFIX="${PREFIX%/}"
fi

DATA_HOME="${XDG_DATA_HOME:-${HOME}/.local/share}"
if [[ "${DATA_HOME}" != "/" ]]; then
    DATA_HOME="${DATA_HOME%/}"
fi

BIN_DEST="${PREFIX}/bin/instally"
ICON_THEME_DIR="${DATA_HOME}/icons/hicolor"
ICON_DEST="${ICON_THEME_DIR}/scalable/apps/${APP_ID}.svg"
DESKTOP_DIR="${DATA_HOME}/applications"
DESKTOP_DEST="${DESKTOP_DIR}/${APP_ID}.desktop"
MIME_DIR="${DATA_HOME}/mime"
MIME_DEST="${MIME_DIR}/packages/${APP_ID}-mime.xml"
METAINFO_DEST="${DATA_HOME}/metainfo/${APP_ID}.metainfo.xml"

TARGETS=(
    "${BIN_DEST}"
    "${DESKTOP_DEST}"
    "${ICON_DEST}"
    "${MIME_DEST}"
    "${METAINFO_DEST}"
)

remove_file() {
    local path="$1"
    if [[ "${DRY_RUN}" -eq 1 ]]; then
        if [[ -e "${path}" || -L "${path}" ]]; then
            echo "[dry-run] rm -f ${path}"
        else
            echo "[dry-run] Would skip (not installed): ${path}"
        fi
    else
        if [[ -e "${path}" || -L "${path}" ]]; then
            rm -f -- "${path}"
            echo "Removed: ${path}"
        else
            echo "Not found (skipping): ${path}"
        fi
    fi
}

echo "Removing instally files..."
for target in "${TARGETS[@]}"; do
    remove_file "${target}"
done

refresh_cache() {
    local tool="$1"
    local dir="$2"
    shift 2
    if ! command -v "${tool}" >/dev/null 2>&1; then
        echo "Skipping ${tool} (not installed)"
        return
    fi

    if [[ "${DRY_RUN}" -eq 1 ]]; then
        printf '[dry-run]'
        printf ' %q' "${tool}" "$@" "${dir}"
        printf '\n'
    elif [[ -d "${dir}" ]]; then
        "${tool}" "$@" "${dir}" || echo "Warning: '${tool}' returned a non-zero status (continuing)." >&2
    else
        echo "Skipping ${tool} (directory does not exist: ${dir})"
    fi
}

echo "Refreshing desktop caches (best-effort)..."
refresh_cache update-mime-database "${MIME_DIR}"
refresh_cache update-desktop-database "${DESKTOP_DIR}"
refresh_cache gtk-update-icon-cache "${ICON_THEME_DIR}" -f -t

echo ""
if [[ "${DRY_RUN}" -eq 1 ]]; then
    echo "Dry run complete. No files were modified."
else
    echo "Instally has been uninstalled."
fi
