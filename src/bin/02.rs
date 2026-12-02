advent_of_code::solution!(2);
use std::collections::HashMap;

pub fn part_one(input: &str) -> Option<u64> {
    let lookup_table = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut current_pos = 0;
    let mut jump_total = 0;

    for c in input.chars() {
        if let Some(n) = lookup_table.get(&c) {
            if *n == current_pos {
                jump_total += 6;
            } else if *n < current_pos {
                jump_total += 6 - current_pos + n;
            } else {
                jump_total += n - current_pos;
            }
            current_pos = *n;
        }
    }

    Some(jump_total as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts: HashMap<char, usize> = HashMap::new();

    for c in input.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    let mut new_order = String::new();
    new_order.push_str("r".repeat(*counts.get(&'r').unwrap_or_else(|| &0)).as_str());
    new_order.push_str("v".repeat(*counts.get(&'v').unwrap_or_else(|| &0)).as_str());
    new_order.push_str("b".repeat(*counts.get(&'b').unwrap_or_else(|| &0)).as_str());
    new_order.push_str("g".repeat(*counts.get(&'g').unwrap_or_else(|| &0)).as_str());
    new_order.push_str("y".repeat(*counts.get(&'y').unwrap_or_else(|| &0)).as_str());
    new_order.push_str("o".repeat(*counts.get(&'o').unwrap_or_else(|| &0)).as_str());
    part_one(&new_order)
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
        let result1 = part_two("vrvbvg");
        assert_eq!(result1, Some(33));

        let result2 = part_two("groovyyoyo");
        assert_eq!(result2, Some(55));

        let result3 = part_two("roygbvroygbvroygbv");
        assert_eq!(result3, Some(103));
    }
}
