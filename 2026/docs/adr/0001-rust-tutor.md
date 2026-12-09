# 1. The Rust tutor is Claude Code configuration

Date: 2026-12-07. Status: accepted.

## Context

AoC 2026 is for practising Rust. We want an AI to learn from, discuss
approaches with and be reviewed by, without it writing the solutions.

## Decision

- Configure Claude Code in `2026/.claude/` (output style, skills, hook,
  sandbox) rather than build an agent. A custom Rust or Agent SDK app was
  rejected as a project that competes with the puzzles.
- The tutor may edit tooling, never solution, test or bench code.
- `daily-template/` is tooling, including its `.rs` stubs: it is part of the
  harness, not a solution (2026-12-08). The `day-*` crates generated from it are
  solution space, apart from their `Cargo.toml`.
- Puzzle help follows a ladder: question, technique name, outline, pseudocode.
- Progress is kept in engram, not in the repo.
- In T3 Code the tutor is its own project rooted at `2026/`, so that the root
  `aoc` project keeps ordinary agent threads.

## Enforcement

The two write paths are closed separately:

- Edit tools: `.claude/hooks/tooling-only.sh` allows a list of tooling files and
  blocks everything else.
- Shell: the sandbox makes the whole of `2026/` read-only. Cargo builds into
  `/var/tmp/aoc-tutor-target`.

The T3 Code tools that hand work to another agent are denied, since that agent
would not have these guards.

## Consequences

- Shell commands that write to the repo (`just create`, `cargo add`,
  `cargo fmt`) are run by the user.
- Both guards cover this project's tutor session only; an ordinary agent session
  started elsewhere is not restricted.
- The spoiler ladder is prompt behaviour, not enforced.
