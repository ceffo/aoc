use nom::{IResult, Parser, character::complete::anychar, combinator::{all_consuming, map_res}, multi::many1};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, waypoints) = parse_input(input)
        .map_err(|e| miette::miette!("Failed to parse input: {}", e))?;
    let total_distance = total_travel_distance(&waypoints);
    Ok(total_distance.to_string())
}

// initial position is always Red
fn total_travel_distance(waypoints: &[Waypoint]) -> u32 {
    waypoints.iter()
        .fold((Waypoint::Red, 0), |(current, total), &next| {
            let distance = current.get_travel_distance(next) as u32;
            (next, total + distance)
        })
        .1
}

fn parse_input(input: &str) -> IResult<&str, Vec<Waypoint>> {
    all_consuming(parse_waypoints).parse(input.trim_end())
}

fn parse_waypoints(input: &str) -> IResult<&str, Vec<Waypoint>> {
    many1(parse_waypoint).parse(input)
}

fn parse_waypoint(input: &str) -> IResult<&str, Waypoint> {
    map_res(anychar, Waypoint::try_from).parse(input)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint { Red, Orange, Yellow, Green, Blue, Violet }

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
    const ALL: [Self; 6] = [Self::Red, Self::Orange, Self::Yellow, Self::Green, Self::Blue, Self::Violet];

    // Returns the number of waypoints traveled from self to next, wrapping around if necessary.
    fn get_travel_distance(self, next: Self ) -> u8 {
        let current_index = self as u8;
        let next_index = next as u8;
        (next_index + WAYPOINTS - current_index - 1) % WAYPOINTS + 1
    }
}

const WAYPOINTS: u8 = Waypoint::ALL.len() as u8;

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    // enum Waypoint { Red, Orange, Yellow, Green, Blue, Violet }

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

    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_total_travel_distance(#[case] input: &str, #[case] expected: u32) {
        let waypoints = parse_input(input).unwrap().1;
        let actual = total_travel_distance(&waypoints);
        assert_eq!(expected, actual);
    }

    #[rstest]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_process(#[case] input: &str, #[case] expected: u32) -> miette::Result<()> {
        assert_eq!(expected.to_string(), process(input)?);
        Ok(())
    }
}
