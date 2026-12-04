use aoc::{grid::Grid, point::Point};

fn accessible(grid: &Grid, p: Point) -> bool {
    let neighbors = Point::ADJACENT
        .iter()
        .filter(|&&dir| grid.get(p + dir) == Some(&b'@'))
        .count();
    neighbors < 4
}

fn part_1(lines: Vec<String>) -> usize {
    let grid = Grid::parse(lines);
    grid.find_all(&b'@').filter(|&p| accessible(&grid, p)).count()
}

fn part_2(lines: Vec<String>) -> usize {
    let mut grid = Grid::parse(lines);
    let mut removed = 0;

    loop {
        let prev = removed;
        let rolls: Vec<Point> = grid.find_all(&b'@').collect();
        for p in rolls {
            if !accessible(&grid, p) {
                continue;
            }
            grid[p] = b'.';
            removed += 1;
        }
        if prev == removed {
            break;
        }
    }

    removed
}

#[cfg(test)]
mod day4 {
    use crate::day4::{part_1, part_2};

    #[test]
    fn test_part_1() {
        let expected = 13;
        let input = r"
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.
";

        assert_eq!(part_1(aoc::lines_str(input)), expected);
    }

    #[test]
    fn test_part_1_real() {
        let expected = 13;
        assert_eq!(part_1(aoc::lines_file("./input/day4.txt")), expected);
    }

    #[test]
    fn test_part_2() {
        let expected = 43;
        let input = r"
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.
";

        assert_eq!(part_2(aoc::lines_str(input)), expected);
    }

    #[test]
    fn test_part_2_real() {
        let expected = 43;
        assert_eq!(part_2(aoc::lines_file("./input/day4.txt")), expected);
    }
}
