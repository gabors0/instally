#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd -- "${SCRIPT_DIR}/.." && pwd)"

APP_ID="io.github.gabors0.Instally"
PREFIX="${HOME}/.local"
BINARY_PATH=""
SKIP_BUILD=0
DRY_RUN=0

usage() {
    cat <<EOF
Usage: $(basename "$0") [OPTIONS]

Native (non-Flatpak) installer for instally and its Linux desktop/MIME files.
Note: Flatpak is the primary distribution format (see packaging/flatpak/build-flatpak.sh).

Options:
  --prefix <dir>    Installation prefix for the binary (default: \$HOME/.local)
  --binary <path>   Use an already-built instally binary instead of compiling
  --skip-build      Skip 'cargo build' and expect target/release/instally to exist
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
        --binary)
            if [[ $# -lt 2 || -z "$2" ]]; then
                echo "Error: --binary requires a file path argument." >&2
                exit 1
            fi
            BINARY_PATH="$2"
            shift 2
            ;;
        --binary=*)
            BINARY_PATH="${1#*=}"
            if [[ -z "${BINARY_PATH}" ]]; then
                echo "Error: --binary requires a non-empty file path argument." >&2
                exit 1
            fi
            shift
            ;;
        --skip-build)
            SKIP_BUILD=1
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

BIN_DIR="${PREFIX}/bin"
BIN_DEST="${BIN_DIR}/instally"
ICON_SRC="${SCRIPT_DIR}/${APP_ID}.svg"
ICON_THEME_DIR="${DATA_HOME}/icons/hicolor"
ICON_DEST="${ICON_THEME_DIR}/scalable/apps/${APP_ID}.svg"
DESKTOP_SRC="${SCRIPT_DIR}/${APP_ID}.desktop"
DESKTOP_DIR="${DATA_HOME}/applications"
DESKTOP_DEST="${DESKTOP_DIR}/${APP_ID}.desktop"
MIME_SRC="${SCRIPT_DIR}/${APP_ID}-mime.xml"
MIME_DIR="${DATA_HOME}/mime"
MIME_DEST="${MIME_DIR}/packages/${APP_ID}-mime.xml"
METAINFO_SRC="${SCRIPT_DIR}/${APP_ID}.metainfo.xml"
METAINFO_DEST="${DATA_HOME}/metainfo/${APP_ID}.metainfo.xml"

if [[ -n "${BINARY_PATH}" ]]; then
    BIN_SRC="${BINARY_PATH}"
else
    BIN_SRC="${REPO_ROOT}/target/release/instally"
fi

# Verify packaging assets exist.
for asset in "${ICON_SRC}" "${DESKTOP_SRC}" "${MIME_SRC}" "${METAINFO_SRC}"; do
    if [[ ! -f "${asset}" ]]; then
        echo "Error: Required packaging file not found: ${asset}" >&2
        exit 1
    fi
done

path_contains_dir() {
    local target="$1"
    if [[ "${target}" != "/" ]]; then
        target="${target%/}"
    fi

    local IFS=':'
    local entry
    for entry in ${PATH:-}; do
        if [[ "${entry}" == "~/"* ]]; then
            entry="${HOME}/${entry#\~/}"
        fi
        if [[ "${entry}" != "/" ]]; then
            entry="${entry%/}"
        fi
        if [[ "${entry}" == "${target}" ]]; then
            return 0
        fi
    done
    return 1
}

format_desktop_exec_path() {
    local path="$1"
    if [[ "${path}" =~ [[:space:]\"\'\\\`\$\<\>\~\|\&\;\*\?\#\(\)] ]]; then
        local escaped="${path//\\/\\\\}"
        escaped="${escaped//\"/\\\"}"
        escaped="${escaped//\`/\\\`}"
        escaped="${escaped//\$/\\\$}"
        printf '"%s"' "${escaped}"
    else
        printf '%s' "${path}"
    fi
}

IN_PATH=0
if path_contains_dir "${BIN_DIR}"; then
    IN_PATH=1
fi

run_cmd() {
    if [[ "${DRY_RUN}" -eq 1 ]]; then
        printf '[dry-run]'
        printf ' %q' "$@"
        printf '\n'
    else
        "$@"
    fi
}

# 1. Build binary unless --binary or --skip-build was provided.
if [[ -n "${BINARY_PATH}" ]]; then
    echo "Using prebuilt binary: ${BIN_SRC}"
elif [[ "${SKIP_BUILD}" -eq 1 ]]; then
    echo "Skipping build (--skip-build); expecting binary at: ${BIN_SRC}"
else
    echo "Building instally release binary..."
    if [[ "${DRY_RUN}" -eq 1 ]]; then
        echo "[dry-run] (cd ${REPO_ROOT} && cargo build --release -p instally-app)"
    else
        if ! command -v cargo >/dev/null 2>&1; then
            echo "Error: 'cargo' not found in PATH. Install Rust or pass --binary <path>." >&2
            exit 1
        fi
        (cd -- "${REPO_ROOT}" && cargo build --release -p instally-app)
    fi
fi

if [[ "${DRY_RUN}" -eq 0 && ! -f "${BIN_SRC}" ]]; then
    echo "Error: Binary not found at '${BIN_SRC}'." >&2
    echo "Build it first or pass --binary <path>." >&2
    exit 1
fi

# 2. Install binary (0755).
echo "Installing binary -> ${BIN_DEST}"
run_cmd install -Dm755 "${BIN_SRC}" "${BIN_DEST}"

# 3. Install scalable SVG icon.
echo "Installing icon -> ${ICON_DEST}"
run_cmd install -Dm644 "${ICON_SRC}" "${ICON_DEST}"

# 4. Install .desktop entry (rewrite Exec/TryExec if <prefix>/bin is not in PATH).
if [[ "${IN_PATH}" -eq 1 ]]; then
    echo "Installing desktop entry -> ${DESKTOP_DEST}"
    run_cmd install -Dm644 "${DESKTOP_SRC}" "${DESKTOP_DEST}"
else
    echo "Installing desktop entry -> ${DESKTOP_DEST} (rewriting Exec/TryExec to ${BIN_DEST}; ${BIN_DIR} is not in PATH)"
    if [[ "${DRY_RUN}" -eq 1 ]]; then
        echo "[dry-run] Rewrite Exec=instally %f -> Exec=$(format_desktop_exec_path "${BIN_DEST}") %f and TryExec=instally -> TryExec=${BIN_DEST} in ${DESKTOP_DEST}"
    else
        TMP_DESKTOP="$(mktemp)"
        trap 'rm -f -- "${TMP_DESKTOP}"' EXIT
        EXEC_BIN="$(format_desktop_exec_path "${BIN_DEST}")"
        while IFS= read -r line || [[ -n "${line}" ]]; do
            case "${line}" in
                Exec=*)
                    printf 'Exec=%s %%f\n' "${EXEC_BIN}"
                    ;;
                TryExec=*)
                    printf 'TryExec=%s\n' "${BIN_DEST}"
                    ;;
                *)
                    printf '%s\n' "${line}"
                    ;;
            esac
        done < "${DESKTOP_SRC}" > "${TMP_DESKTOP}"
        install -Dm644 "${TMP_DESKTOP}" "${DESKTOP_DEST}"
        rm -f -- "${TMP_DESKTOP}"
        trap - EXIT
    fi
fi

# 5. Install AppImage shared-mime-info XML and AppStream metainfo.
echo "Installing MIME definition -> ${MIME_DEST}"
run_cmd install -Dm644 "${MIME_SRC}" "${MIME_DEST}"

echo "Installing AppStream metainfo -> ${METAINFO_DEST}"
run_cmd install -Dm644 "${METAINFO_SRC}" "${METAINFO_DEST}"

# 6. Best-effort refresh of MIME, desktop, and icon caches.
refresh_cache() {
    local tool="$1"
    shift
    if command -v "${tool}" >/dev/null 2>&1; then
        if [[ "${DRY_RUN}" -eq 1 ]]; then
            printf '[dry-run]'
            printf ' %q' "${tool}" "$@"
            printf '\n'
        else
            "${tool}" "$@" || echo "Warning: '${tool}' returned a non-zero status (continuing)." >&2
        fi
    else
        echo "Skipping ${tool} (not installed)"
    fi
}

echo "Refreshing desktop caches (best-effort)..."
refresh_cache update-mime-database "${MIME_DIR}"
refresh_cache update-desktop-database "${DESKTOP_DIR}"
refresh_cache gtk-update-icon-cache -f -t "${ICON_THEME_DIR}"

# 7. Clear summary.
echo ""
if [[ "${DRY_RUN}" -eq 1 ]]; then
    echo "Dry run complete. No files were modified."
else
    echo "Instally has been installed successfully!"
fi
echo ""
echo "Installed locations:"
echo "  Binary:        ${BIN_DEST}"
echo "  Icon:          ${ICON_DEST}"
echo "  Desktop entry: ${DESKTOP_DEST}"
echo "  MIME package:  ${MIME_DEST}"
echo "  Metainfo:      ${METAINFO_DEST}"
echo ""
echo "How to use:"
echo "  - In your file manager (Dolphin, Files/Nautilus, Thunar, Nemo), right-click"
echo "    any .AppImage file and choose 'Open With -> Instally'."
if [[ "${IN_PATH}" -eq 1 ]]; then
    echo "  - Or launch from a terminal with: instally [path/to/App.AppImage]"
else
    echo "  - Or launch from a terminal with: ${BIN_DEST} [path/to/App.AppImage]"
    echo "  - Tip: Add '${BIN_DIR}' to your PATH to run 'instally' directly."
    echo "    (The desktop launcher already uses the full path so menu & Open With work immediately.)"
fi
