use crate::common::*;

#[tracing::instrument(skip_all)]
pub fn process(input: &str) -> miette::Result<String> {
    let (_, waypoints) =
        parse_input(input).map_err(|e| miette::miette!("Failed to parse input: {}", e))?;

    let total_distance = reorder_waypoints(&waypoints)
        .iter()
        .map(|&(_, d)| d as u32)
        .sum::<u32>();
    Ok(total_distance.to_string())
}

// Greedy reorder: from Red, always go next to the farthest waypoint still left.
// Returns the new order, each waypoint paired with the distance travelled to reach it.
#[tracing::instrument(skip_all)]
fn reorder_waypoints(waypoints: &[Waypoint]) -> Vec<(Waypoint, u8)> {
    let mut remaining = count_waypoints(waypoints);
    let mut reordered = Vec::with_capacity(waypoints.len());
    let mut current = Waypoint::Red;
    for _ in 0..waypoints.len() {
        let (next, distance) = farthest_first(current)
            .find(|&(w, _)| remaining[w as usize] > 0)
            .expect("one waypoint is left for each remaining iteration");

        remaining[next as usize] -= 1;
        reordered.push((next, distance));
        current = next;
    }
    reordered
}

// How many times each waypoint appears, indexed by `waypoint as usize`.
fn count_waypoints(waypoints: &[Waypoint]) -> [u32; WAYPOINTS as usize] {
    let mut counts = [0; WAYPOINTS as usize];
    for &waypoint in waypoints {
        counts[waypoint as usize] += 1;
    }
    counts
}

// Every waypoint with its travel distance from `from`, farthest first.
fn farthest_first(from: Waypoint) -> impl Iterator<Item = (Waypoint, u8)> {
    (1..=WAYPOINTS).rev().map(move |d| (from.add(d), d))
}

#[cfg(test)]
mod tests {
    use super::*;
    use Waypoint::*;
    use rstest::rstest;

    #[rstest]
    #[case(&[], [0, 0, 0, 0, 0, 0])]
    #[case(&[Red, Orange, Yellow, Green, Blue, Violet], [1, 1, 1, 1, 1, 1])]
    #[case(&[Orange, Red, Red], [2, 1, 0, 0, 0, 0])]
    #[case(&[Violet, Violet, Violet], [0, 0, 0, 0, 0, 3])]
    fn test_count_waypoints(
        #[case] waypoints: &[Waypoint],
        #[case] expected: [u32; WAYPOINTS as usize],
    ) {
        assert_eq!(expected, count_waypoints(waypoints));
    }

    #[rstest]
    #[case(Red, [Red, Violet, Blue, Green, Yellow, Orange])]
    #[case(Green, [Green, Yellow, Orange, Red, Violet, Blue])]
    #[case(Violet, [Violet, Blue, Green, Yellow, Orange, Red])]
    fn test_farthest_first(#[case] from: Waypoint, #[case] order: [Waypoint; 6]) {
        let expected: Vec<_> = order.into_iter().zip([6, 5, 4, 3, 2, 1]).collect();
        assert_eq!(
            expected,
            farthest_first(from).collect::<Vec<_>>()
        );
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
        assert_eq!(
            expected,
            reordered.iter().map(|&(w, _)| w).collect::<Vec<_>>()
        );
        assert_eq!(
            total,
            reordered.iter().map(|&(_, d)| d as u32).sum::<u32>()
        );
    }

    // Tries every input of 0 to 6 waypoints.
    #[test]
    fn test_reorder_waypoints_invariants() {
        let mut inputs: Vec<Vec<Waypoint>> = vec![vec![]];
        for _ in 0..=6 {
            for input in &inputs {
                let reordered = reorder_waypoints(input);

                let visited: Vec<_> = reordered.iter().map(|&(w, _)| w).collect();
                assert_eq!(
                    count_waypoints(input),
                    count_waypoints(&visited),
                    "input: {input:?}"
                );

                let mut current = Red;
                for (i, &(next, distance)) in reordered.iter().enumerate() {
                    assert_eq!(
                        current.get_travel_distance(next),
                        distance,
                        "input: {input:?}"
                    );
                    // greedy: nothing left to visit was farther than the one picked
                    assert!(
                        visited[i..]
                            .iter()
                            .all(|&w| current.get_travel_distance(w) <= distance),
                        "input: {input:?}"
                    );
                    current = next;
                }
            }
            // extend every input by one waypoint, in all possible ways
            inputs = inputs
                .iter()
                .flat_map(|input| Waypoint::ALL.map(|w| [input.as_slice(), &[w]].concat()))
                .collect();
        }
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("vvvvvv", 35)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    #[case("rybryb\n", 32)] // trailing newline, as in the input file
    fn test_process(#[case] input: &str, #[case] expected: u32) -> miette::Result<()> {
        assert_eq!(expected.to_string(), process(input)?);
        Ok(())
    }

    #[rstest]
    #[case("")]
    #[case("rxb")]
    fn test_process_rejects_invalid_input(#[case] input: &str) {
        assert!(process(input).is_err());
    }
}
