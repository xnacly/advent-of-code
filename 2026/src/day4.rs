fn part1(lines: Vec<String>) -> Result<usize, Box<dyn std::error::Error>> {
    let mut sum = 0;
    for l in lines {}
    Ok(sum)
}

fn part2(lines: Vec<String>) -> Result<usize, Box<dyn std::error::Error>> {
    Ok(0)
}

#[cfg(test)]
mod day4 {
    use crate::day4::{part1, part2};

    #[test]
    fn test_part1() {
        let expected = 16;
        let input = "
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(part1(aoc::lines_str(input)).unwrap(), expected);
    }

    #[test]
    fn test_part1_real() {
        dbg!(part1(aoc::lines_file("./input/day4.txt")).unwrap());
    }

    //     #[test]
    //     fn test_part2() {
    //      let expected = 0;
    //      let input = "";
    //      assert_eq!(part1(aoc::lines_str(input)).unwrap(), expected);
    //     }

    //     #[test]
    //     fn test_part2_real() {
    //         dbg!(part2(aoc::lines_file("./input/day4.txt")).unwrap());
    //     }
}
