// Code and tests shared by part 1 and part 2: the domain types, the parser,
// helpers both parts call. Start a part with `use crate::common::*;`.
//
// Anything only one part needs stays in that part's file. `mod common` is
// private on purpose: in a release build (`just solve`) an item nobody uses
// warns, which is the cleanup check.

#[cfg(test)]
mod tests {
    // Tests for what lives above go here, so they run once, not once per part.
    // use super::*;
}
