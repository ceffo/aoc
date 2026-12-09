use crate::common::*;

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

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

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
