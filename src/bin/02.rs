use std::collections::HashMap;

use advent_of_code::parser::{self, TrackWaypoint};
use itertools::Itertools;
use strum::EnumCount;

advent_of_code::solution!(2);

const VARIANT_COUNT: u64 = TrackWaypoint::COUNT as u64;

fn calculate_distance(source: i8, dest: i8) -> u64 {
    match dest - source {
        a if a <= 0 => VARIANT_COUNT - a.unsigned_abs() as u64,
        a => a as u64,
    }
}

fn take_step(
    grouped_program: &mut HashMap<TrackWaypoint, usize>,
    item: TrackWaypoint,
) -> Option<TrackWaypoint> {
    match grouped_program.get_mut(&item) {
        Some(a) if *a > 1 => {
            *a -= 1;
            Some(item)
        }
        Some(_) => {
            grouped_program.remove(&item);
            Some(item)
        }
        None => None,
    }
}

fn take_longest_step(
    grouped_program: &mut HashMap<TrackWaypoint, usize>,
    current_location: &mut i8,
    distance_accumulated: &mut u64,
) {
    let furthest_step = grouped_program
        .keys()
        .copied()
        .max_by_key(|key| calculate_distance(*current_location, *key as i8))
        .unwrap();

    *distance_accumulated += calculate_distance(*current_location, furthest_step as i8);
    take_step(grouped_program, furthest_step);
    *current_location = furthest_step as i8;
}

pub fn part_one(input: &str) -> Option<u64> {
    let (_, train_program) = parser::parse_track_program(input).ok()?;
    let mut current_location = TrackWaypoint::Red as i8;
    let mut distance_accumulated = 0;

    train_program.iter().for_each(|instruction| {
        let dest = *instruction as i8;
        let distance = calculate_distance(current_location, dest);
        current_location = dest;
        distance_accumulated += distance;
    });

    Some(distance_accumulated)
}
pub fn part_two(input: &str) -> Option<u64> {
    let (_, train_program) = parser::parse_track_program(input).ok()?;
    let mut current_location = TrackWaypoint::Red as i8;
    let mut distance_accumulated = 0;
    let mut grouped_program = train_program.iter().copied().counts();

    while !grouped_program.is_empty() {
        take_longest_step(
            &mut grouped_program,
            &mut current_location,
            &mut distance_accumulated,
        );
    }

    Some(distance_accumulated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(25));
    }
}
