use advent_of_code::parser::MapItem;

advent_of_code::solution!(3);

fn find_squares(map: Vec<Vec<MapItem>>) -> Option<u64> {
    let rowcount = map.len();
    for row in 0..rowcount {
        for col in 0..map[row].len() {
            if tree_exists(&map, (row, col)) {}
        }
    }
    None
}

fn tree_exists(map: &Vec<Vec<MapItem>>, (row, col): (usize, usize)) -> bool {
    matches!(map.get(row).and_then(|r| r.get(col)), Some(MapItem::Tree))
}

pub fn part_one(input: &str) -> Option<u64> {
    let (_, map) = advent_of_code::parser::parse_map(input).ok()?;
    find_squares(map);
    None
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
