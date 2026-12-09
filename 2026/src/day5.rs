use aoc::iter::CartesianIter;
use std::collections::HashSet;

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum Instr {
    Atom { a: char },
    Mul { a: char },
    Div { a: char },
    Replace { a: char, b: char },
    Oct,
    Bksp,
}

pub trait AsNum {
    fn as_num(&self) -> usize;
}

impl AsNum for String {
    fn as_num(self: &Self) -> usize {
        self.parse().unwrap()
    }
}

impl AsNum for char {
    fn as_num(self: &Self) -> usize {
        self.to_digit(10).unwrap() as usize
    }
}

impl Instr {
    fn eval_one(acum: &str, op: &Self) -> Option<String> {
        let mut acum = acum.to_string();

        match *op {
            Instr::Atom { a } => acum.push(a),
            Instr::Mul { a } => acum = (acum.as_num() * a.as_num()).to_string(),
            Instr::Div { a } => acum = (acum.as_num() / a.as_num()).to_string(),
            Instr::Replace { a, b } => {
                if acum.is_empty() {
                    acum = String::from("0");
                } else {
                    acum = acum.chars().map(|c| if c == a { b } else { c }).collect();
                }
            }
            Instr::Oct => acum = format!("{:o}", acum.as_num()),
            Instr::Bksp => {
                let _ = acum.pop();
                if acum.is_empty() {
                    acum = String::from("0");
                }
            }
        };

        if acum.len() > 4 { None } else { Some(acum) }
    }

    fn eval(ops: &[Self]) -> usize {
        let mut acum = String::from("0");
        for op in ops {
            if let Some(a) = Self::eval_one(&acum, op) {
                acum = a;
            }
        }
        acum.as_num()
    }

    fn many_from(input: &str) -> Vec<Self> {
        input
            .split_whitespace()
            .map(|l| {
                let inner = l.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
                match inner.chars().collect::<Vec<_>>()[..] {
                    [a] => Instr::Atom { a },
                    ['*', a] => Instr::Mul { a },
                    ['/', a] => Instr::Div { a },
                    [a, '-', '>', b] => Instr::Replace { a, b },
                    _ if inner == "oct" => Instr::Oct,
                    _ if inner == "bksp" => Instr::Bksp,
                    _ => unreachable!(),
                }
            })
            .collect()
    }
}

fn part1(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let input = Instr::many_from(input);
    Ok(CartesianIter::<_, 0>::new(&input)
        .map(|presses| Instr::eval(&presses))
        .chain(CartesianIter::<_, 1>::new(&input).map(|presses| Instr::eval(&presses)))
        .chain(CartesianIter::<_, 2>::new(&input).map(|presses| Instr::eval(&presses)))
        .chain(CartesianIter::<_, 3>::new(&input).map(|presses| Instr::eval(&presses)))
        .collect::<HashSet<usize>>()
        .iter()
        .sum())
}

fn part2(input: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let instrs = Instr::many_from(input);

    // JESUS FUCKING CHRIST HOW :( this is so insanely hard, what the hell even is pruning DFS

    fn generate(instructions: &[Instr]) -> HashSet<usize> {
        let mut results = HashSet::from([0usize]);
        let mut visited = HashSet::from(["0".to_string()]);
        let mut stack = vec!["0".to_string()];

        while let Some(accumulator) = stack.pop() {
            for op in instructions {
                let Some(next) = Instr::eval_one(&accumulator, op) else {
                    continue;
                };

                results.insert(next.as_num());

                if visited.insert(next.clone()) {
                    stack.push(next);
                }
            }
        }

        results
    }

    Ok(generate(&instrs).iter().sum())
}

#[cfg(test)]
mod day5 {
    use crate::day5::{part1, part2};

    #[test]
    fn test_part1() {
        let expected = 4268;
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part1(input).unwrap(), expected);
    }

    #[test]
    fn test_part1_real() {
        dbg!(part1(&aoc::string("./input/day5.txt")).unwrap());
    }

    #[test]
    fn test_part2() {
        let expected = 35332647;
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part2(input).unwrap(), expected);
    }

    #[test]
    fn test_part2_real() {
        dbg!(part2(&aoc::string("./input/day5.txt")).unwrap());
    }
}
