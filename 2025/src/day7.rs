use aoc::{grid::Grid, point::Point};

fn part1(lines: Vec<String>) -> Result<usize, Box<dyn std::error::Error>> {
    let mut grid = Grid::parse(lines);
    let (width, height) = grid.dimensions();
    let mut count = 0;
    for y in 0..height {
        for x in 0..width {
            let p = Point::new(x, y);
            let cur = grid[p];
            if let Some(&prev) = grid.get(p + Point::UP) {
                match prev {
                    b'S' => grid[p] = b'|',
                    b'|' if b'^' == cur => {
                        grid[p + Point::LEFT] = b'|';
                        grid[p + Point::RIGHT] = b'|';
                        count += 1;
                    }
                    b'|' => grid[p] = b'|',
                    _ => (),
                }
            }
        }
    }
    dbg!(grid);
    Ok(count)
}

fn part2(lines: Vec<String>) -> Result<usize, Box<dyn std::error::Error>> {
    Ok(0)
}

#[cfg(test)]
mod day7 {
    use crate::day7::{part1, part2};

    #[test]
    fn test_part1() {
        let expected = 21;
        let input = r".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";
        assert_eq!(part1(aoc::lines_str(input)).unwrap(), expected);
    }

    // #[test]
    // fn test_part1_real() {
    //     dbg!(part1(aoc::lines_file("./input/day7.txt")).unwrap());
    // }

    //     #[test]
    //     fn test_part2() {
    //      let expected = 0;
    //      let input = "";
    //      assert_eq!(part1(aoc::lines_str(input)).unwrap(), expected);
    //     }

    //     #[test]
    //     fn test_part2_real() {
    //         dbg!(part2(aoc::lines_file("./input/day7.txt")).unwrap());
    //     }
}
