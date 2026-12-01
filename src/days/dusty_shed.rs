use crate::{aoc_test, day::Day};
use std::collections::HashMap;

struct DustyShed;

impl Day for DustyShed {
    type Input = Vec<u32>;

    fn parse(lines: impl Iterator<Item = std::io::Result<String>>) -> Self::Input {
        lines
            .filter_map(|line| line.ok())
            .map(|l| l.parse::<u32>().unwrap())
            .collect()
    }

    fn part_a(input: &Self::Input) -> impl std::fmt::Display {
        let mut map = HashMap::<u32, u32>::new();

        for id in input {
            *map.entry(*id).or_insert(0) += 1;
        }

        let mut pairs: Vec<_> = map.iter().collect();

        pairs.sort_by(|a, b| b.1.cmp(&a.1));

        let total = pairs[0].0 * pairs[1].0 * pairs[2].0;

        total
    }

    fn part_b(input: &Self::Input) -> impl std::fmt::Display {
        let mut map = HashMap::<u32, u32>::new();

        for id in input {
            *map.entry(*id).or_insert(0) += 1;
        }

        let mut pairs: Vec<_> = map.iter().collect();

        pairs.sort_by(|a, b| a.1.cmp(&b.1));

        let total = pairs[0].0 * pairs[1].0 * pairs[2].0;

        total
    }
}

aoc_test!(DustyShed, "day1", 186276, 193050, 84238448, 388672872);
