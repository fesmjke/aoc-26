use crate::{aoc_test, day::Day};

struct FoggyForest;

#[derive(Debug)]
struct Square {
    corner: (usize, usize),
    w: usize,
}

impl Day for FoggyForest {
    type Input = Vec<(usize, usize)>;

    fn parse(lines: impl Iterator<Item = std::io::Result<String>>) -> Self::Input {
        lines
            .filter_map(|l| l.ok())
            .enumerate()
            .flat_map(|(line_index, line)| {
                line.char_indices()
                    .filter_map(move |(col_index, ch)| {
                        (ch == '#').then_some((line_index, col_index))
                    })
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    fn part_a(input: &Self::Input) -> impl std::fmt::Display {
        let w = input.iter().max_by(|x, y| x.0.cmp(&y.0)).unwrap();
        let h = input.iter().max_by(|x, y| x.1.cmp(&y.1)).unwrap();

        let w = w.0;

        let mut squares = Vec::new();

        for corner in input.iter() {
            for i in 1..=w {
                let b = (corner.0 + i, corner.1); // corner.x + i
                let c = (corner.0, corner.1 + i); // corner.y + i
                let d = (corner.0 + i, corner.1 + i); // corner.x + i corner.y + 1

                let targets = Vec::from([b, c, d]);

                let temp = targets
                    .iter()
                    .map(|x| input.contains(x))
                    .collect::<Vec<_>>();

                if temp.iter().all(|x| *x == true) {
                    squares.push(Square {
                        corner: *corner,
                        w: i,
                    });
                }
            }
        }

        squares.len()
    }

    fn part_b(input: &Self::Input) -> impl std::fmt::Display {
        -1
    }
}

aoc_test!(FoggyForest, "day3", 30, 0, 427, 0);
