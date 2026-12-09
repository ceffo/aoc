use nom::{IResult, Parser, character::complete::anychar, combinator::{all_consuming, map_res}, multi::many1};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, waypoints) = parse_input(input)
        .map_err(|e| miette::miette!("Failed to parse input: {}", e))?;
    
    let total_distance = reorder_waypoints(&waypoints)
        .iter()
        .map(|&(_, d)| d as u32)
        .sum::<u32>();
    Ok(total_distance.to_string())
}

// Returns the index of the waypoint in `waypoints` that has the highest travel distance from `start`.
fn get_highest_travel_distance(start: &Waypoint, waypoints: &[Waypoint]) -> (usize, u8) {
    waypoints.iter()
        .enumerate()
        .map(|(i, &next)| (i, start.get_travel_distance(next)))
        .max_by_key(|(_, distance)| *distance)
        .unwrap_or((0, 0))
}

// Greedy reorder: from Red, always go next to the waypoint with the highest travel distance.
// Returns the new order, each waypoint paired with the distance travelled to reach it.
fn reorder_waypoints(waypoints: &[Waypoint]) -> Vec<(Waypoint, u8)> {
    let mut remaining = waypoints.to_vec();
    let mut current = Waypoint::Red;
    let mut reordered = Vec::with_capacity(remaining.len());
    for i in 0..remaining.len() {
        let (index, distance) = get_highest_travel_distance(&current, &remaining[i..]);
        swap_head(&mut remaining[i..], index);
        current = remaining[i];
        reordered.push((current, distance));
    }
    reordered
}

fn swap_head<T>(xs: &mut [T], i: usize) {
    if i < xs.len() {
        xs.swap(0, i);
    }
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

    #[rstest]
    #[case(vec![1, 2, 3, 4], 2, vec![3, 2, 1, 4])]
    #[case(vec![1, 2, 3, 4], 3, vec![4, 2, 3, 1])]
    #[case(vec![1, 2, 3, 4], 1, vec![2, 1, 3, 4])]
    #[case(vec![1, 2, 3, 4], 0, vec![1, 2, 3, 4])] // swap with self
    #[case(vec![1, 2, 3, 4], 4, vec![1, 2, 3, 4])] // out of bounds: no-op
    #[case(vec![1, 2, 3, 4], usize::MAX, vec![1, 2, 3, 4])] // out of bounds: no-op
    #[case(vec![1], 0, vec![1])]
    #[case(vec![], 0, vec![])] // empty slice: no-op
    fn test_swap_head(#[case] mut input: Vec<i32>, #[case] i: usize, #[case] expected: Vec<i32>) {
        swap_head(&mut input, i);
        assert_eq!(expected, input);
    }

    use Waypoint::*;

    #[rstest]
    #[case(Red, vec![Orange, Yellow, Violet], 2)] // distances 1, 2, 5
    #[case(Red, vec![Violet, Yellow, Orange], 0)] // distances 5, 2, 1
    #[case(Red, vec![Orange, Violet, Yellow], 1)] // max in the middle
    #[case(Red, vec![Red, Violet], 0)] // staying on the same waypoint costs a full lap (6)
    #[case(Yellow, vec![Orange, Green], 0)] // wraps around: Yellow->Orange is 5, Yellow->Green is 1
    #[case(Violet, vec![Red, Orange, Violet], 2)] // Violet->Violet is a full lap
    #[case(Blue, vec![Green], 0)] // single element
    #[case(Red, vec![Violet, Orange, Violet], 2)] // tie: max_by_key keeps the last maximum
    #[case(Red, vec![], 0)] // empty slice falls back to 0
    fn test_get_highest_travel_distance(
        #[case] start: Waypoint,
        #[case] waypoints: Vec<Waypoint>,
        #[case] expected: usize,
    ) {
        assert_eq!(expected, get_highest_travel_distance(&start, &waypoints).0);
    }

    #[rstest]
    #[case("rybryb", "rrbbyy", 32)]
    #[case("vrvbvg", "rvvvbg", 33)]
    #[case("roygbv", "rvbgyo", 31)]
    #[case("vvvvvv", "vvvvvv", 35)]
    #[case("r", "r", 6)]
    fn test_reorder_waypoints(#[case] input: &str, #[case] order: &str, #[case] total: u32) {
        let waypoints = parse_input(input).unwrap().1;
        let expected = parse_input(order).unwrap().1;
        let reordered = reorder_waypoints(&waypoints);
        assert_eq!(expected, reordered.iter().map(|&(w, _)| w).collect::<Vec<_>>());
        assert_eq!(total, reordered.iter().map(|&(_, d)| d as u32).sum::<u32>());
    }

    #[test]
    fn test_swap_head_on_subslice_only_touches_subslice() {
        let mut xs = [1, 2, 3, 4, 5];
        swap_head(&mut xs[2..], 2);
        assert_eq!([1, 2, 5, 4, 3], xs);
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("vvvvvv", 35)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_process(#[case] input: &str, #[case] expected: u32) -> miette::Result<()> {
        assert_eq!(expected.to_string(), process(input)?);
        Ok(())
    }
}
