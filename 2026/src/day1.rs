use std::{cmp::Ordering, collections::HashMap};

fn inner<F>(lines: Vec<String>, ord: F) -> Result<usize, Box<dyn std::error::Error>>
where
    F: FnMut(&(usize, i64), &(usize, i64)) -> Ordering,
{
    let mut map: HashMap<usize, i64> = HashMap::new();
    for ref i in lines
        .into_iter()
        .map(|l| l.trim().parse::<usize>().unwrap())
    {
        let rhs = map.get(i).map(|r| *r).unwrap_or_default();
        map.insert(*i, rhs + 1);
    }
    let mut v: Vec<_> = map.into_iter().collect();
    v.sort_by(ord);
    Ok(v.last_chunk::<3>()
        .unwrap()
        .into_iter()
        .map(|(key, _)| *key)
        .reduce(|acum, cur| acum * cur)
        .unwrap_or_default())
}

fn part1(lines: Vec<String>) -> Result<usize, Box<dyn std::error::Error>> {
    inner(lines, |(_, a), (_, b)| a.cmp(b))
}

fn part2(lines: Vec<String>) -> Result<usize, Box<dyn std::error::Error>> {
    inner(lines, |(_, a), (_, b)| b.cmp(a))
}

#[cfg(test)]
mod day1 {
    use crate::day1::{part1, part2};

    #[test]
    fn test_part1() {
        let expected = 186276;
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(part1(aoc::lines_str(input)).unwrap(), expected);
    }

    #[test]
    fn test_part1_real() {
        dbg!(part1(aoc::lines_file("./input/day1.txt")).unwrap());
    }

    #[test]
    fn test_part2() {
        let expected = 193050;
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(part2(aoc::lines_str(input)).unwrap(), expected);
    }

    #[test]
    fn test_part2_real() {
        dbg!(part2(aoc::lines_file("./input/day1.txt")).unwrap());
    }
}
