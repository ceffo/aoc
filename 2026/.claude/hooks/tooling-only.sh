#!/usr/bin/env bash
# PreToolUse guard: the tutor may edit tooling and
# nothing else. Anything not listed is blocked, and
# any failure of this script blocks too (exit 2).
set -euo pipefail
trap 'echo "Blocked: tooling-only guard failed" >&2; exit 2' ERR

path=$(jq -er '.tool_input.file_path // .tool_input.notebook_path')
root=$(cd -P "${CLAUDE_PROJECT_DIR:?}" && pwd)

# Resolved by hand: macOS has no `realpath -m`.
case "$path" in
  /*) abs=$path ;;
  *) abs=$root/$path ;;
esac
case "$abs/" in
  */../*) echo "Blocked: '..' in $path" >&2; exit 2 ;;
esac
if [[ -L $abs ]]; then
  echo "Blocked: $path is a symlink" >&2
  exit 2
fi
dir=$(dirname "$abs")
rest=$(basename "$abs")
while [[ ! -d $dir ]]; do
  rest=$(basename "$dir")/$rest
  dir=$(dirname "$dir")
done
abs=$(cd -P "$dir" && pwd)/$rest
rel=${abs#"$root"/}

case "$rel" in
  /*) ;; # outside the project: blocked
  justfile | rustfmt.toml | clippy.toml | bacon.toml) exit 0 ;;
  Cargo.toml | day-*/Cargo.toml | daily-template/Cargo.toml) exit 0 ;;
  daily-template/cargo-generate.toml) exit 0 ;;
  .env.tpl | README.md | .config/nextest.toml) exit 0 ;;
  scripts/*) exit 0 ;;
  docs/*) exit 0 ;;
  .claude/skills/*) exit 0 ;;
  .claude/ouput-styles/*) exit 0 ;;
esac

echo "Blocked: $rel is not tooling. The user writes all solution, test and bench code. Explain the change in chat and let them type it." >&2
exit 2
