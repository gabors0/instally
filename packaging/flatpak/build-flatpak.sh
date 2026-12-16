#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd -- "${SCRIPT_DIR}/../.." && pwd)"

APP_ID="io.github.gabors0.Instally"
FLATHUB_REPO_URL="https://flathub.org/repo/flathub.flatpakrepo"

MODE=""
DO_INSTALL=0
BUNDLE_OUT=""
SKIP_CARGO_BUILD=0
DRY_RUN=0

usage() {
    cat <<EOF
Usage: $(basename "$0") [OPTIONS]

Build, install, or bundle the Instally Flatpak (${APP_ID}).

Options:
  --full-sdk            Build from source inside the Flatpak Rust SDK
                        using io.github.gabors0.Instally.yml (default)
  --local-binary        Package a host-built release binary using
                        io.github.gabors0.Instally.local.yml (fast local build)
  --skip-build          With --local-binary, skip running 'cargo build' and
                        use an existing target/release/instally binary
  --install             Install the built Flatpak to the current user (--user)
  --bundle <out.flatpak>
                        Export a single-file .flatpak bundle to <out.flatpak>
  --dry-run             Print planned commands without modifying anything
  -h, --help            Show this help message and exit

Examples:
  $(basename "$0") --local-binary --install
  $(basename "$0") --local-binary --bundle dist/instally.flatpak
  $(basename "$0") --full-sdk --install
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --local-binary)
            if [[ -n "${MODE}" && "${MODE}" != "local-binary" ]]; then
                echo "Error: --local-binary and --full-sdk are mutually exclusive." >&2
                exit 1
            fi
            MODE="local-binary"
            shift
            ;;
        --full-sdk)
            if [[ -n "${MODE}" && "${MODE}" != "full-sdk" ]]; then
                echo "Error: --local-binary and --full-sdk are mutually exclusive." >&2
                exit 1
            fi
            MODE="full-sdk"
            shift
            ;;
        --skip-build)
            SKIP_CARGO_BUILD=1
            shift
            ;;
        --install)
            DO_INSTALL=1
            shift
            ;;
        --bundle)
            if [[ $# -lt 2 || -z "$2" ]]; then
                echo "Error: --bundle requires an output .flatpak file path." >&2
                exit 1
            fi
            BUNDLE_OUT="$2"
            shift 2
            ;;
        --bundle=*)
            BUNDLE_OUT="${1#*=}"
            if [[ -z "${BUNDLE_OUT}" ]]; then
                echo "Error: --bundle requires a non-empty output .flatpak file path." >&2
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

if [[ -z "${MODE}" ]]; then
    MODE="full-sdk"
fi

if [[ "${MODE}" == "local-binary" ]]; then
    MANIFEST="${SCRIPT_DIR}/${APP_ID}.local.yml"
else
    MANIFEST="${SCRIPT_DIR}/${APP_ID}.yml"
fi

if [[ ! -f "${MANIFEST}" ]]; then
    echo "Error: Flatpak manifest not found: ${MANIFEST}" >&2
    exit 1
fi

FLATPAK_WORK_DIR="${REPO_ROOT}/target/flatpak"
BUILD_DIR="${FLATPAK_WORK_DIR}/build-${MODE}"
STATE_DIR="${FLATPAK_WORK_DIR}/state"
REPO_DIR="${FLATPAK_WORK_DIR}/repo"
LOCAL_BIN="${REPO_ROOT}/target/release/instally"

run_cmd() {
    if [[ "${DRY_RUN}" -eq 1 ]]; then
        printf '[dry-run]'
        printf ' %q' "$@"
        printf '\n'
    else
        "$@"
    fi
}

if [[ "${DRY_RUN}" -eq 0 ]]; then
    if ! command -v flatpak-builder >/dev/null 2>&1; then
        echo "Error: 'flatpak-builder' not found in PATH." >&2
        exit 1
    fi
    if [[ "${DO_INSTALL}" -eq 1 || -n "${BUNDLE_OUT}" ]]; then
        if ! command -v flatpak >/dev/null 2>&1; then
            echo "Error: 'flatpak' not found in PATH." >&2
            exit 1
        fi
    fi
fi

# 1. For --local-binary, build the host release binary unless --skip-build was given.
if [[ "${MODE}" == "local-binary" ]]; then
    if [[ "${SKIP_CARGO_BUILD}" -eq 1 ]]; then
        echo "Using existing host release binary: ${LOCAL_BIN}"
    else
        echo "Building host release binary (cargo build --release -p instally-app)..."
        if [[ "${DRY_RUN}" -eq 1 ]]; then
            echo "[dry-run] (cd ${REPO_ROOT} && cargo build --release -p instally-app)"
        else
            if ! command -v cargo >/dev/null 2>&1; then
                echo "Error: 'cargo' not found in PATH. Install Rust or pass --skip-build with an existing binary." >&2
                exit 1
            fi
            (cd -- "${REPO_ROOT}" && cargo build --release -p instally-app)
        fi
    fi

    if [[ "${DRY_RUN}" -eq 0 && ! -f "${LOCAL_BIN}" ]]; then
        echo "Error: Expected host binary not found at '${LOCAL_BIN}'." >&2
        exit 1
    fi
fi

# 2. Build Flatpak with flatpak-builder.
echo "Building Flatpak (${MODE}) using ${MANIFEST}..."
run_cmd mkdir -p "${FLATPAK_WORK_DIR}"

BUILDER_ARGS=(
    --force-clean
    "--state-dir=${STATE_DIR}"
)

if [[ -n "${BUNDLE_OUT}" || "${DO_INSTALL}" -eq 0 ]]; then
    BUILDER_ARGS+=("--repo=${REPO_DIR}")
fi

if [[ "${DO_INSTALL}" -eq 1 ]]; then
    BUILDER_ARGS+=(--user --install)
fi

run_cmd flatpak-builder "${BUILDER_ARGS[@]}" "${BUILD_DIR}" "${MANIFEST}"

# 3. Export single-file .flatpak bundle if requested.
if [[ -n "${BUNDLE_OUT}" ]]; then
    BUNDLE_DIR="$(dirname -- "${BUNDLE_OUT}")"
    if [[ "${BUNDLE_DIR}" != "." ]]; then
        run_cmd mkdir -p "${BUNDLE_DIR}"
    fi
    echo "Creating Flatpak bundle -> ${BUNDLE_OUT}"
    run_cmd flatpak build-bundle \
        "--runtime-repo=${FLATHUB_REPO_URL}" \
        "${REPO_DIR}" \
        "${BUNDLE_OUT}" \
        "${APP_ID}"
fi

# 4. Summary.
echo ""
if [[ "${DRY_RUN}" -eq 1 ]]; then
    echo "Dry run complete. No files were modified."
else
    echo "Flatpak build complete (${APP_ID})."
fi

if [[ "${DO_INSTALL}" -eq 1 ]]; then
    echo "  Run with:       flatpak run ${APP_ID} [path/to/App.AppImage]"
    echo "  Uninstall with: flatpak uninstall --user ${APP_ID}"
fi
if [[ -n "${BUNDLE_OUT}" ]]; then
    echo "  Bundle path:    ${BUNDLE_OUT}"
    echo "  Install bundle: flatpak install --user ${BUNDLE_OUT}"
fi
if [[ "${DO_INSTALL}" -eq 0 && -z "${BUNDLE_OUT}" ]]; then
    echo "  OSTree repo:    ${REPO_DIR}"
    echo "  Tip: Re-run with --install or --bundle <out.flatpak> to install or distribute."
fi
