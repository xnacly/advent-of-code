fn part1(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
    #[derive(Debug, PartialEq, Eq, Hash)]
    enum Instr {
        Atom { a: u8 },
        Mul { a: u8 },
        Div { a: u8 },
        Replace { a: u8, b: u8 },
        Oct,
        Bksp,
    }

    let mut stack = vec![];
    for lexeme in input.split_whitespace() {
        let inner = &lexeme[1..lexeme.len() - 1];
        stack.push(match *inner.as_bytes() {
            [a] => Instr::Atom { a },
            [b'*', a] => Instr::Mul { a },
            [b'/', a] => Instr::Div { a },
            [a, b'-', b'>', b] => Instr::Replace { a, b },
            _ if inner == "oct" => Instr::Oct,
            _ if inner == "bksp" => Instr::Bksp,
            _ => unreachable!(),
        })
    }

    dbg!(stack);

    Ok(0)
}

fn part2(lines: Vec<String>) -> Result<usize, Box<dyn std::error::Error>> {
    Ok(0)
}

#[cfg(test)]
mod day5 {
    use crate::day5::{part1, part2};

    #[test]
    fn test_part1() {
        let expected = 0;
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part1(input).unwrap(), expected);
    }

    #[test]
    fn test_part1_real() {
        dbg!(part1(&aoc::string("./input/day5.txt")).unwrap());
    }

    //     #[test]
    //     fn test_part2() {
    //      let expected = 0;
    //      let input = "";
    //      assert_eq!(part2(aoc::lines_str(input)).unwrap(), expected);
    //     }

    //     #[test]
    //     fn test_part2_real() {
    //         dbg!(part2(aoc::lines_file("./input/day5.txt")).unwrap());
    //     }
}
