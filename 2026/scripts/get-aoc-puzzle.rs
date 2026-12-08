#!/usr/bin/env -S cargo +nightly -Zscript
---cargo
[package]
edition = "2024"
[dependencies]
htmd = "0.7"
reqwest = { version = "0.13", features=["blocking"] }
scraper = "0.29"
---

//! Fetch a day's puzzle text as Markdown, so the tutor can read it.
//!
//! Usage: get-aoc-puzzle.rs day-01
//!
//! The text goes to the user's cache directory, never into the repo:
//! Advent of Code asks people not to redistribute puzzle text.

use reqwest::{blocking::Client, header::COOKIE};
use scraper::{Html, Selector};
use std::{env, error::Error, fs, path::PathBuf};

const YEAR: u32 = 2026;

fn main() -> Result<(), Box<dyn Error>> {
    let arg = env::args().nth(1).ok_or("usage: get-aoc-puzzle.rs day-01")?;
    let day: u32 = arg
        .strip_prefix("day-")
        .and_then(|n| n.parse().ok())
        .ok_or_else(|| format!("day `{arg}` must be formatted as `day-01`"))?;
    let session = env::var("SESSION").map_err(|_| "SESSION is not set")?;

    let url = format!("https://adventofcode.com/{YEAR}/day/{day}");
    println!("sending to `{url}`");
    let page = Client::builder()
        .user_agent("aoc-puzzle-fetch")
        .build()?
        .get(&url)
        .header(COOKIE, format!("session={session}"))
        .send()?
        .error_for_status()?
        .text()?;

    // One <article> per unlocked part: part 2 appears once part 1 is solved.
    let selector = Selector::parse("article.day-desc")?;
    let parts = Html::parse_document(&page)
        .select(&selector)
        .map(|article| htmd::convert(&article.html()))
        .collect::<Result<Vec<_>, _>>()?;
    if parts.is_empty() {
        return Err("no puzzle text found in the page".into());
    }

    let cache = env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .ok_or("neither XDG_CACHE_HOME nor HOME is set")?;
    let dir = cache.join("aoc").join(YEAR.to_string());
    fs::create_dir_all(&dir)?;
    let file = dir.join(format!("{arg}.md"));
    fs::write(&file, parts.join("\n\n"))?;
    println!("wrote {} ({} part(s))", file.display(), parts.len());

    Ok(())
}
