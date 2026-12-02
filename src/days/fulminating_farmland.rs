use crate::{aoc_test, day::Day};

struct FulminatingFarmland;

impl Day for FulminatingFarmland {
    type Input = String;

    fn parse(lines: impl Iterator<Item = std::io::Result<String>>) -> Self::Input {
        lines.filter_map(|l| l.ok()).collect()
    }

    fn part_a(input: &Self::Input) -> impl std::fmt::Display {
        let waypoint: Vec<char> = "roygbv".chars().collect();
        let program = input.as_str();

        let mut total_distance = 0;
        let mut waypoint_iter = waypoint.into_iter().cycle();

        waypoint_iter.next(); // skip starting position

        for pc in program.chars() {
            let mut distance = 0;

            for _ in 0..6 {
                let c = waypoint_iter.next().unwrap();
                distance += 1;

                if pc == c {
                    break;
                }
            }

            total_distance += distance;
        }

        total_distance
    }

    fn part_b(input: &Self::Input) -> impl std::fmt::Display {
        -1
    }
}

aoc_test!(FulminatingFarmland, "day2", 16, -1, 3690, -1);
