// Code and tests shared by part 1 and part 2: the domain types, the parser,
// helpers both parts call. Start a part with `use crate::common::*;`.
//
// Anything only one part needs stays in that part's file. `mod common` is
// private on purpose: in a release build (`just solve`) an item nobody uses
// warns, which is the cleanup check.

use nom::{IResult, Parser, character::complete::anychar, combinator::{all_consuming, map_res}, multi::many1};

pub(crate) fn parse_input(input: &str) -> IResult<&str, Vec<Waypoint>> {
    all_consuming(parse_waypoints).parse(input.trim_end())
}

pub(crate) fn parse_waypoints(input: &str) -> IResult<&str, Vec<Waypoint>> {
    many1(parse_waypoint).parse(input)
}

pub(crate) fn parse_waypoint(input: &str) -> IResult<&str, Waypoint> {
    map_res(anychar, Waypoint::try_from).parse(input)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Waypoint { Red, Orange, Yellow, Green, Blue, Violet }

// Implement TryFrom<char> for Waypoint to allow conversion from a character to a Waypoint.
impl TryFrom<char> for Waypoint {
    type Error = char;
    
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            other => Err(other),
        }
    }
}

impl Waypoint {
    pub(crate) const ALL: [Self; 6] = [Self::Red, Self::Orange, Self::Yellow, Self::Green, Self::Blue, Self::Violet];

    // Addition in modular arithmetic
    pub(crate) fn add(self, n: u8) -> Self {
        // reducing n to make sure we don't overflow the u8 range, and then wrapping around using modulo
        Self::ALL[((self as u8 + n % WAYPOINTS) % WAYPOINTS) as usize]      
    }

    // Returns the number of waypoints traveled from self to next, wrapping around if necessary.
    pub(crate) fn get_travel_distance(self, next: Self ) -> u8 {
        let current_index = self as u8;
        let next_index = next as u8;
        (next_index + WAYPOINTS - current_index - 1) % WAYPOINTS + 1
    }
}

pub(crate) const WAYPOINTS: u8 = Waypoint::ALL.len() as u8;

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case(Waypoint::Red, 0, Waypoint::Red)]
    #[case(Waypoint::Red, 1, Waypoint::Orange)]
    #[case(Waypoint::Red, 2, Waypoint::Yellow)]
    #[case(Waypoint::Red, 3, Waypoint::Green)]
    #[case(Waypoint::Red, 4, Waypoint::Blue)]
    #[case(Waypoint::Red, 5, Waypoint::Violet)]
    #[case(Waypoint::Red, 6, Waypoint::Red)]
    #[case(Waypoint::Red, 7, Waypoint::Orange)]
    #[case(Waypoint::Orange, 0, Waypoint::Orange)]
    #[case(Waypoint::Orange, 1, Waypoint::Yellow)]
    #[case(Waypoint::Orange, 2, Waypoint::Green)]
    #[case(Waypoint::Orange, 3, Waypoint::Blue)]
    #[case(Waypoint::Orange, 4, Waypoint::Violet)]
    #[case(Waypoint::Orange, 5, Waypoint::Red)]
    #[case(Waypoint::Orange, 6, Waypoint::Orange)]
    #[case(Waypoint::Orange, 255, Waypoint::Blue)]
    fn test_add(#[case] waypoint: Waypoint, #[case] n: u8, #[case] expected: Waypoint) {
        let actual = waypoint.add(n);
        assert_eq!(expected, actual);
    }

    #[rstest]
    #[case(Waypoint::Red, Waypoint::Orange, 1)]
    #[case(Waypoint::Red, Waypoint::Yellow, 2)]
    #[case(Waypoint::Red, Waypoint::Green, 3)]
    #[case(Waypoint::Red, Waypoint::Blue, 4)]
    #[case(Waypoint::Red, Waypoint::Violet, 5)]
    #[case(Waypoint::Red, Waypoint::Red, 6)]
    #[case(Waypoint::Orange, Waypoint::Yellow, 1)]
    #[case(Waypoint::Orange, Waypoint::Green, 2)]
    #[case(Waypoint::Orange, Waypoint::Blue, 3)]
    #[case(Waypoint::Orange, Waypoint::Violet, 4)]
    #[case(Waypoint::Orange, Waypoint::Red, 5)]
    #[case(Waypoint::Orange, Waypoint::Orange, 6)]
    fn test_travel(#[case] current: Waypoint, #[case] next: Waypoint, #[case] expected: u8) {
        let actual = current.get_travel_distance(next);
        assert_eq!(expected, actual);
    }

    #[rstest]
    #[case("r", Waypoint::Red)]
    #[case("o", Waypoint::Orange)]
    #[case("y", Waypoint::Yellow)]
    #[case("g", Waypoint::Green)]
    #[case("b", Waypoint::Blue)]
    #[case("v", Waypoint::Violet)]
    fn test_parse_waypoint(#[case] input: &str, #[case] expected: Waypoint) {
        let actual = parse_waypoint(input).unwrap().1;
        assert_eq!(expected, actual);
    }

    #[rstest]
    #[case("ro", vec![Waypoint::Red, Waypoint::Orange])]
    #[case("ryg", vec![Waypoint::Red, Waypoint::Yellow, Waypoint::Green])]
    fn test_parse_input(#[case] input: &str, #[case] expected: Vec<Waypoint>) {
        let actual = parse_input(input).unwrap().1;
        assert_eq!(expected, actual);
    }
}
