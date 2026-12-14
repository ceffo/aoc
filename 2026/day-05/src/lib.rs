// Dead code is expected while a day is in progress. Release builds
// (`just solve`) still warn, which is the cleanup check.
#![cfg_attr(debug_assertions, allow(dead_code))]

mod common;
pub mod custom_error;
mod machine;
pub mod part1;
pub mod part2;
