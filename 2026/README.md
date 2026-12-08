# Advent of Code 2026

NOTE: this is from Chris Biscardi. I loved his scaffolding and I took it as it is!
His Github is [here](https://github.com/ChristopherBiscardi/advent-of-code)

----

This year I've pre-set up a series of functionality for testing, benchmarking, and otherwise evaluating the performance of our Rust programs.

`just work <day> <part>` runs `bacon`, which repeats these on every change, stopping at the first failure:

```
cargo check
cargo nextest run
cargo clippy
```

## Rust tutor

`just tutor` opens Claude Code as a tutor: sounding board and reviewer that never writes the solution. Start it from this directory, since the setup in `.claude/` only loads from here.

In T3 Code, use a project whose folder is this directory, with a Claude model and new threads set to run locally (a worktree thread starts at the repository root, without the tutor).

| Command | What it does |
|---|---|
| `/hint` | one more rung of help on the current part |
| `/explore` | discuss an approach, no code |
| `/evaluate <day>` | correctness, complexity, performance, idiom |
| `/wrap <day>` | record what you practised |

Everything else, including tooling questions, is plain conversation. The design is in [docs/adr/0001-rust-tutor.md](docs/adr/0001-rust-tutor.md).

## Quick setup

Rust comes from `rustup` on both systems. Nightly is only needed by the scripts in `scripts/`, so stable stays the default.

```shell
rustup toolchain install nightly
```

Arch Linux (Wayland):

```shell
sudo pacman -S --needed just jq bacon cargo-nextest cargo-generate cargo-flamegraph perf wl-clipboard bubblewrap socat
```

macOS:

```shell
brew install just jq bacon cargo-nextest cargo-generate
cargo install flamegraph
```

## Session cookie

The puzzle-input and puzzle-text scripts read `SESSION` from `.env` (gitignored). The cookie is kept in 1Password; `.env.tpl` is the tracked template and `op inject` hydrates it:

```shell
just hydrate-env "op://<vault>/<item>/<field>"
```

## Prepare for a new day

```shell
just create <day>
```

## Puzzle text

```shell
just get-puzzle <day>
```

This writes the puzzle as Markdown to `~/.cache/aoc/2026/<day>.md` (or under `$XDG_CACHE_HOME`), where the tutor can read it. It stays outside the repo because Advent of Code asks people not to redistribute puzzle text. Run it again after solving part 1 to get part 2.

## Just

Just is used to partially document all tasks, so you (the person reading this) can see what commands we were running and perhaps run them yourself on your own codebase.

I also thought it would be neat to maybe have scripts that run flamegraphs for all of the days and parts easily, so that they could be checked in and viewable on github and generally make it easier to run and document the running of various tools.

## cargo-flamegraph

Flamegraphs are great for identifying what's taking up time in a program!

[cargo-flamegraph][cargo-flamegraph] will output an SVG that contains a flamegraph of the given program.

## Divan

Usually I use criterion for benchmarking but this year I wanted to try out a new benchmarking tool called [Divan][divan].

I don't have a strong reason for using [Divan over criterion][divan:compared-to-criterion] other than to get to know the crate a bit better.

You can learn more about Divan in the [announcement post][divan-announcement].

## cargo-nextest

[cargo-nextest][cargo-nextest] is "a next-generation test runner for Rust projects". Basically that means it includes [an interesting execution model][cargo-nextest-execution-model] than can be great for projects with a _lot_ of tests.

As of this year's AoC, [cargo-nextest][cargo-nextest] doesn't run doctests yet, so while that won't be an issue for us it is something to be aware of if you're using nextest in a "real project". (Basically that means you also run `cargo test --doc`).

cargo-nextest has what I consider [a positive relationship with the regular `cargo test`](https://nexte.st/book/how-it-works.html#contributing-features-back-to-cargo) and is rightfully a nice place to be experimenting with new testing UX. `cargo test` works well and `cargo nextest` is a forward-looking place for experimentation.

## tracing

The [tracing][tracing] crate is (in my opinion) the modern standard tracing and logging infrastructure tool in the Rust ecosystem. It is maintained by the same group of people working on the tokio async runtime and is extremely widely used.

For advent of code we could get away with using `println!` and `dbg!` but [tracing][tracing] offers not only rich span and event tracking, but also integration with other tools like [tracy][tracy].

## tracy

Tracy is a profiling tool I'd like to get better at using, especially for profiling Bevy games. It is the least-known tool on this list for me.

- [tracing_tracy][tracing_tracy]
- [Tracy][tracy]

Additional steps are needed for Tracy to work. On macOS:

```shell
brew install tracy
```

[cargo-flamegraph]: https://github.com/flamegraph-rs/flamegraph
[tracing_tracy]: https://docs.rs/tracing-tracy/0.10.4/tracing_tracy/index.html
[tracy]: https://github.com/wolfpld/tracy
[divan]: https://github.com/nvzqz/divan
[divan-announcement]: https://nikolaivazquez.com/blog/divan/
[divan:compared-to-criterion]: https://nikolaivazquez.com/blog/divan/#compared-to-criterion
[cargo-nextest]: https://nexte.st/
[cargo-nextest-execution-model]: https://nexte.st/book/how-it-works.html
[tracing]: https://docs.rs/tracing/0.1.40/tracing/index.html
