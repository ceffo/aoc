---
name: evaluate
description: Review a solution for correctness, complexity, performance and idiom.
disable-model-invocation: true
argument-hint: "<day> [part]"
---

Evaluate the user's solution for $ARGUMENTS. If no day is given, take the one
changed most recently.

First run its tests, `cargo clippy` and, if it passes, `cargo bench`. Report
failures as they are. If it does not yet give the right answer, stay on the
spoiler ladder and review only the Rust.

Then report, most important first:

1. **Correctness**: inputs that would break it, panics, overflow.
2. **Complexity**: time and space in terms of the input's own dimensions, with
   the line that dominates.
3. **Performance**: measured timings, then allocations, cloning, hashing, data
   layout. Say which are worth doing at this input size and which are not.
4. **Idiom**: at most three things, each with the concept behind it.
5. **What was good.**

Describe changes; do not rewrite their code. End with one thing to try.
