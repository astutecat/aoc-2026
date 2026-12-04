use std::{collections::HashSet, hint::select_unpredictable};

use advent_of_code::parser::{MapItem, Position};

advent_of_code::solution!(3);

fn find_squares(trees: HashSet<Position>, max_length: usize) -> Option<u64> {
    let square_count: usize = trees
        .iter()
        .map(|&pos| {
            (1..=max_length)
                .filter_map(|size| {
                    if square_exists(&trees, pos, size) {
                        Some(pos)
                    } else {
                        None
                    }
                })
                .count()
        })
        .sum();
    Some(square_count as u64)
}

fn square_exists(trees: &HashSet<Position>, position: Position, size: usize) -> bool {
    let corners = [
        position,
        Position {
            x: position.x,
            y: position.y + size,
        },
        Position {
            x: position.x + size,
            y: position.y,
        },
        Position {
            x: position.x + size,
            y: position.y + size,
        },
    ];
    itertools::all(corners, |pos| trees.contains(&pos))
}

fn tree_exists(map: &Vec<Vec<MapItem>>, position: Position) -> bool {
    matches!(
        map.get(position.x).and_then(|r| r.get(position.y)),
        Some(MapItem::Tree)
    )
}

pub fn part_one(input: &str) -> Option<u64> {
    let (_, map) = advent_of_code::parser::parse_map(input).ok()?;
    let width = map[0].len();
    let trees: HashSet<Position> = map
        .iter()
        .enumerate()
        .flat_map(|(x, row)| (0..row.len()).map(move |y| Position { x, y }))
        .filter(|&pos| tree_exists(&map, pos))
        .collect();
    find_squares(trees, width)
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
