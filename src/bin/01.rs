use std::collections::HashMap;
advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u32> {
    let mut numbers: HashMap<u32, i32> = HashMap::new();

    for line in input.lines() {
        let id = line.parse::<u32>().unwrap();
        *numbers.entry(id).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = numbers.iter().collect();
    entries.sort_by_key(|e| e.1 * -1);

    if entries.len() < 3 {
        return None;
    }

    Some(entries[0].0 * entries[1].0 * entries[2].0)
}

pub fn part_two(input: &str) -> Option<u32> {
    let mut numbers: HashMap<u32, i32> = HashMap::new();

    for line in input.lines() {
        let id = line.parse::<u32>().unwrap();
        *numbers.entry(id).or_insert(0) += 1;
    }

    let mut entries: Vec<_> = numbers.iter().collect();
    entries.sort_by_key(|e| e.1 * 1);

    if entries.len() < 3 {
        return None;
    }

    Some(entries[0].0 * entries[1].0 * entries[2].0)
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
