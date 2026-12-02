#!/usr/bin/env bash
# Reproduce the development environment from a clean checkout.
#
# Usage: scripts/init.sh [--skip-checks]
#
# Verifies the documented prerequisites (docs/DEVELOPMENT.md), installs the locked dependencies,
# creates .env from .env.example, confirms the Git hooks, and runs the baseline checks.
# Every problem is reported with the action that fixes it; the script exits 1 if any remain.
set -u

SKIP_CHECKS=0
for arg in "$@"; do
  case "$arg" in
    --skip-checks) SKIP_CHECKS=1 ;;
    -h | --help)
      sed -n '2,8p' "$0" | sed 's/^# \{0,1\}//'
      exit 0
      ;;
    *)
      echo "error: unknown option '$arg'. Usage: scripts/init.sh [--skip-checks]" >&2
      exit 2
      ;;
  esac
done

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT" || exit 1

# rustup and the gitleaks download folder are not always on the PATH of a fresh Git Bash.
for dir in "$HOME/.cargo/bin" "$HOME/.local/bin"; do
  [ -d "$dir" ] && PATH="$dir:$PATH"
done
export PATH

FAILURES=0
fail() {
  echo "  [FAIL] $1" >&2
  echo "         fix: $2" >&2
  FAILURES=$((FAILURES + 1))
}
ok() { echo "  [ OK ] $1"; }

echo "==> Checking prerequisites"
command -v git > /dev/null 2>&1 && ok "git $(git --version | cut -d' ' -f3)" ||
  fail "git is not installed" "install Git for Windows from https://git-scm.com"
command -v pnpm > /dev/null 2>&1 && ok "pnpm $(pnpm --version)" ||
  fail "pnpm is not installed" "run: npm install -g pnpm@12.25.1 (needs Node.js from https://nodejs.org)"
if command -v rustup > /dev/null 2>&1 && command -v cargo > /dev/null 2>&1; then
  ok "$(cargo --version)"
else
  fail "Rust (rustup and cargo) is not installed" "install rustup from https://rustup.rs, then reopen the terminal"
fi
command -v gitleaks > /dev/null 2>&1 && ok "gitleaks $(gitleaks version)" ||
  fail "gitleaks is not installed" "download it from https://github.com/gitleaks/gitleaks/releases and put it on your PATH"

case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN*)
    vswhere="${PROGRAMFILES_X86:-C:/Program Files (x86)}/Microsoft Visual Studio/Installer/vswhere.exe"
    if [ -x "$vswhere" ] && [ -n "$("$vswhere" -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2> /dev/null)" ]; then
      ok "MSVC build tools"
    else
      fail "Visual Studio Build Tools with the C++ workload were not found" \
        "install them from https://visualstudio.microsoft.com/visual-cpp-build-tools/"
    fi
    ;;
esac

if [ "$FAILURES" -gt 0 ]; then
  echo "==> $FAILURES prerequisite problem(s). Fix them, then run scripts/init.sh again." >&2
  exit 1
fi

step() {
  echo "==> $1"
  shift
  if ! "$@"; then
    echo "  [FAIL] command failed: $*" >&2
    echo "         fix: read the error above, correct it, and run scripts/init.sh again (it is safe to re-run)." >&2
    exit 1
  fi
}

step "Installing locked dependencies (also installs the Git hooks)" pnpm install --frozen-lockfile
step "Installing the pinned Rust toolchain" rustup toolchain install

if [ -f .env ]; then
  echo "==> .env already exists, leaving it unchanged"
else
  step "Creating .env from .env.example (keep it out of Git)" cp .env.example .env
fi

echo "==> Checking the Git hooks"
hooks_path="$(git config --get core.hooksPath || true)"
if [ "$hooks_path" != ".husky/_" ]; then
  fail "the husky hooks are not active (core.hooksPath is '${hooks_path:-unset}')" "run: pnpm exec husky"
  exit 1
fi
ok "hooks active (core.hooksPath=$hooks_path)"

if [ "$SKIP_CHECKS" -eq 1 ]; then
  echo "==> Skipping the baseline checks (--skip-checks)"
else
  step "Baseline: secret scan" gitleaks dir . --redact --no-banner
  step "Baseline: Rust format" cargo fmt --manifest-path src-tauri/Cargo.toml --check
  step "Baseline: Rust lint" cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
  step "Baseline: Rust tests" cargo test --manifest-path src-tauri/Cargo.toml
  step "Baseline: ESLint" pnpm lint
  step "Baseline: Prettier" pnpm format:check
  step "Baseline: type check" pnpm tsc --noEmit
  step "Baseline: frontend tests" pnpm test
fi

echo "==> Environment ready."
