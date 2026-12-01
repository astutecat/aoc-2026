use std::cmp::Reverse;

use advent_of_code::parser;
use itertools::Itertools;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let (_, numbers) = parser::one_number_per_line(input).ok()?;
    let mut items = numbers.iter().counts().into_iter().collect::<Vec<_>>();
    items.sort_unstable_by_key(|&(_, v)| Reverse(v));
    let top3 = items.into_iter().take(3).collect::<Vec<_>>();
    Some(top3.into_iter().map(|(k, _)| k).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let (_, numbers) = parser::one_number_per_line(input).ok()?;
    let mut items = numbers.iter().counts().into_iter().collect::<Vec<_>>();
    items.sort_unstable_by_key(|&(_, v)| v);
    let top3 = items.into_iter().take(3).collect::<Vec<_>>();
    Some(top3.into_iter().map(|(k, _)| k).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
