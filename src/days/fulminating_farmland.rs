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
        let mut total_distance = 0;
        let program = input.as_str();

        let waypoint: Vec<char> = "roygbv".chars().collect();

        let mut temp = vec![];
        for waypoint_c in waypoint.iter() {
            let ns = program.chars().filter(|&x| x == *waypoint_c).count();
            temp.push((waypoint_c.to_string(), ns));
        }

        let mut s = String::new();

        s.push_str(&"r".repeat(temp[0].1));

        for (_, n) in temp[1..].iter().rev().enumerate() {
            s.push_str(&n.0.as_str().repeat(n.1));
        }

        let mut waypoint_iter = waypoint.into_iter().cycle();
        waypoint_iter.next(); // skip starting position

        for pc in s.chars() {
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
}

aoc_test!(FulminatingFarmland, "day2", 16, 25, 3690, 6115);
