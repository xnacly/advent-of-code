use std::collections::HashSet;

use aoc::grid::Grid;

/// count the number of times that four trees occur exactly at the four corners of a grid-aligned square
fn part1(lines: Vec<String>) -> Result<usize, Box<dyn std::error::Error>> {
    let g = Grid::parse(lines).trim().map(|_, &b| b == b'#');
    let (width, _) = g.dimensions();

    let mut count = 0;
    for tl in g.find_all(&true) {
        for d in 1..width {
            let tr = tl.offset(d, 0);
            let bl = tl.offset(0, d);
            let br = tl.offset(d, d);

            if let Some([true, true, true]) = g.get_all([tr, bl, br]) {
                count += 1;
            }
        }
    }

    Ok(count)
}

fn part2(lines: Vec<String>) -> Result<usize, Box<dyn std::error::Error>> {
    let g = Grid::parse(lines).trim().map(|_, &b| b == b'#');

    let candidates: Vec<_> = g.find_all(&true).collect();
    let mut dedup = HashSet::new();
    for i in 0..candidates.len() {
        for j in (i + 1)..candidates.len() {
            let a = candidates[i];
            let b = candidates[j];
            let edge = b - a;

            for r in [edge.turn_left(), edge.turn_right()] {
                let (c, d) = (a + r, b + r);

                if let (Some(true), Some(true)) = (g.get(c), g.get(d)) {
                    // needs dedup since it counts double due to checking all enumerations and left
                    // / right turn
                    let mut corners = [a, b, c, d];
                    corners.sort_unstable();
                    dedup.insert(corners);
                }
            }
        }
    }

    Ok(dedup.len())
}

#[cfg(test)]
mod day3 {
    use crate::day3::{part1, part2};

    #[test]
    fn test_part1() {
        vec![
            (
                "
#...#
.....
.....
.....
#...#
",
                1,
            ),
            (
                "
            .#..#
            .....
            .....
            .#..#
            .....
            ",
                1,
            ),
            (
                "

            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
            ",
                2,
            ),
            (
                "

            #.#.#
            .....
            #.#.#
            .....
            #.#.#
            ",
                5,
            ),
            (
                "
            #####
            #####
            #####
            #####
            #####
            ",
                30,
            ),
        ]
        .into_iter()
        .for_each(|(input, expected)| {
            assert_eq!(part1(aoc::lines_str(input)).unwrap(), expected);
        });
    }

    #[test]
    fn test_part1_real() {
        dbg!(part1(aoc::lines_file("./input/day3.txt")).unwrap());
    }

    #[test]
    fn test_part2() {
        vec![
            (
                "
#...#
.....
.....
.....
#...#
",
                1,
            ),
            (
                "
.#...
....#
.....
#....
...#.
            ",
                1,
            ),
            (
                "
..#..
.....
#...#
.....
..#..
            ",
                1,
            ),
            (
                "
....#..
.......
#......
.......
......#
.......
..#....
            ",
                1,
            ),
            (
                "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
            ",
                6,
            ),
            (
                "
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
            ",
                6,
            ),
            (
                "
#.###
.##.#
##.##
.#.#.
.##.#
            ",
                5,
            ),
            (
                "
#######
#######
#######
#######
#######
#######
#######
            ",
                196,
            ),
        ]
        .into_iter()
        .for_each(|(input, expected)| {
            assert_eq!(part2(aoc::lines_str(input)).unwrap(), expected);
        });
    }

    #[test]
    fn test_part2_real() {
        dbg!(part2(aoc::lines_file("./input/day3.txt")).unwrap());
    }
}
