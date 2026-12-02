// both of these were crazy hard for me, jesus christ

fn part1(program: &[u8]) -> Result<usize, Box<dyn std::error::Error>> {
    let order = "roygbv".repeat(4096);
    let mut pos = 1;
    for w in program {
        let next = order[pos..].find(*w as char).unwrap() + 1;
        pos += next;
    }
    Ok(pos - 1)
}

fn part2(program: &[u8]) -> Result<usize, Box<dyn std::error::Error>> {
    Ok(6 * program.len()
        - program
            .iter()
            .map(|&b| {
                6 - match b {
                    b'r' => 6,
                    b'o' => 1,
                    b'y' => 2,
                    b'g' => 3,
                    b'b' => 4,
                    b'v' => 5,
                    _ => unreachable!(),
                }
            })
            .max()
            .unwrap())
}

#[cfg(test)]
mod day2 {
    use crate::day2::{part1, part2};

    #[test]
    fn test_part1() {
        vec![
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ]
        .into_iter()
        .for_each(|(input, expected)| {
            assert_eq!(part1(input.as_bytes()).unwrap(), expected);
        })
    }

    #[test]
    fn test_part1_real() {
        dbg!(part1(&aoc::bytes("./input/day2.txt")).unwrap());
    }

    #[test]
    fn test_part2() {
        vec![
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ]
        .into_iter()
        .for_each(|(input, expected)| {
            assert_eq!(part2(input.as_bytes()).unwrap(), expected);
        })
    }

    #[test]
    fn test_part2_real() {
        dbg!(part2(&aoc::bytes("./input/day2.txt")).unwrap());
    }
}
