#!/usr/bin/env bash
# PreToolUse guard: the tutor may edit tooling and
# nothing else. Anything not listed is blocked, and
# any failure of this script blocks too (exit 2).
set -euo pipefail
trap 'echo "Blocked: tooling-only guard failed" >&2; exit 2' ERR

path=$(jq -er '.tool_input.file_path // .tool_input.notebook_path')
root=$(realpath -m "${CLAUDE_PROJECT_DIR:?}")
abs=$(cd "$root" && realpath -m -- "$path")
rel=${abs#"$root"/}

case "$rel" in
  /*) ;; # outside the project: blocked
  justfile | rustfmt.toml | clippy.toml | bacon.toml) exit 0 ;;
  Cargo.toml | day-*/Cargo.toml | daily-template/Cargo.toml) exit 0 ;;
  daily-template/cargo-generate.toml) exit 0 ;;
  .env.tpl | README.md | .config/nextest.toml) exit 0 ;;
  scripts/*) exit 0 ;;
esac

echo "Blocked: $rel is not tooling. The user writes all solution, test and bench code. Explain the change in chat and let them type it." >&2
exit 2
