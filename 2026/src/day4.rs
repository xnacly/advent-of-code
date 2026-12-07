fn inner(l: &[u8]) -> usize {
    (1..=l.len())
        .find(|&p| {
            let mut slot = vec![b'?'; p];
            l.iter().enumerate().all(|(i, &c)| {
                if c == b'?' {
                    return true;
                }
                if slot[i % p] == b'?' {
                    slot[i % p] = c;
                }
                slot[i % p] == c
            })
        })
        .unwrap()
}

fn part1(lines: Vec<String>) -> Result<usize, Box<dyn std::error::Error>> {
    Ok(lines
        .into_iter()
        .filter(|l| !l.is_empty())
        .map(|l| inner(l.trim().as_bytes()))
        .sum())
}

fn part2(line: &[u8]) -> Result<usize, Box<dyn std::error::Error>> {
    Ok(inner(line))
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

    #[test]
    fn test_part2() {
        let expected = 16;
        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!(part2(&input.as_bytes()).unwrap(), expected);
    }

    #[test]
    fn test_part2_real() {
        let input = aoc::bytes("./input/day4.txt")
            .trim_ascii()
            .to_vec()
            .into_iter()
            .filter(|b| !b.is_ascii_whitespace())
            .collect::<Vec<u8>>();
        dbg!(part2(&input).unwrap());
    }
}
