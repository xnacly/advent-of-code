use aoc::{grid::Grid, point::Point};

/// count the number of times that four trees occur exactly at the four corners of a grid-aligned square
fn part1(lines: Vec<String>) -> Result<usize, Box<dyn std::error::Error>> {
    let grid = Grid::from_vec(&lines);

    let mut count = 0;
    for y in 0..(grid.height as usize) {
        for x in 0..(grid.width as usize) {
            let Some(b'#') = grid.get(y, x) else { continue };
            // +1 to skip over j
            for k in x + 1..(grid.width as usize) {
                let Some(b'#') = grid.get(y, k) else { continue };

                let dist = k - x;
                if let Some(b'#') = grid.get(y + dist, x)
                    && let Some(b'#') = grid.get(y, x + dist)
                {
                    count += 1;
                }
            }
        }
    }

    Ok(count)
}

fn part2(lines: Vec<String>) -> Result<usize, Box<dyn std::error::Error>> {
    Ok(0)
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

    // #[test]
    // fn test_part1_real() {
    //     dbg!(part1(aoc::lines_file("./input/day3.txt")).unwrap());
    // }

    //     #[test]
    //     fn test_part2() {
    //      let expected = 0;
    //      let input = "";
    //      assert_eq!(part1(aoc::lines_str(input)).unwrap(), expected);
    //     }

    //     #[test]
    //     fn test_part2_real() {
    //         dbg!(part2(aoc::lines_file("./input/day3.txt")).unwrap());
    //     }
}
