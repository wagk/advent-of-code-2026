use std::{convert::Infallible, str::FromStr};

use itertools::Itertools;

const GIVEN_SEQUENCE: &str = "roygbv";

fn waypoints() -> impl Iterator {
    GIVEN_SEQUENCE.chars().cycle()
}

#[derive(Debug, Hash)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

struct Waypoints(Vec<Waypoint>);

impl FromStr for Waypoints {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let chain = s
            .chars()
            .map(|c| match c {
                'r' => Waypoint::Red,
                'o' => Waypoint::Orange,
                'y' => Waypoint::Yellow,
                'g' => Waypoint::Green,
                'b' => Waypoint::Blue,
                'v' => Waypoint::Violet,
                _ => panic!("unhandled waypoint character"),
            })
            .collect::<Vec<_>>();

        Ok(Waypoints(chain))
    }
}

/// We can totally precompute, for every waypoint sequence, the
/// distance between waypoints A and B for any 2 waypoints. So lets do
/// that.
struct DisplacementTable(std::collections::HashMap<(Waypoint, Waypoint), usize>);

impl DisplacementTable {
    /// For each pair in the cartesian product
    fn calculate(sequence: &Waypoints) -> Self {
        let pairs = sequence
            .0
            .iter()
            .cartesian_product(sequence.0.iter())
            .map(|(wp1, wp2)| {
                // TODO (pangt):
                ((wp1, wp2), find_displacement(wp2, wp2))
            });

        todo!()
    }
}

fn solution(waypoints: impl Iterator, program: impl AsRef<str>) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanity_check() {
        assert_eq!(solution(waypoints(), "obbvb"), 16);
        assert_eq!(solution(waypoints(), "roygbv"), 11);
        assert_eq!(solution(waypoints(), "vbgyor"), 30);
        assert_eq!(solution(waypoints(), "vvvvvv"), 35);
    }
}
