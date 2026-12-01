advent_of_code::solution!(1);

use std::collections::HashMap;

pub fn part_one(input: &str) -> Option<i32> {
    let mut counts: HashMap<i32, usize> = HashMap::new();

    input
        .lines()
        .map(|line| line.trim().parse::<i32>().unwrap())
        .for_each(|n| *counts.entry(n).or_insert(0) += 1);

    let mut top_three: Vec<(i32, usize)> = counts.into_iter().collect();

    top_three.sort_by(|a, b| b.1.cmp(&a.1));

    let top_three = top_three.into_iter().take(3);

    let mut mult: i32 = 1;
    for (value, count) in top_three {
        mult = mult * value;
    }
    Some(mult)
}

pub fn part_two(input: &str) -> Option<i32> {
    let mut counts: HashMap<i32, usize> = HashMap::new();

    input
        .lines()
        .map(|line| line.trim().parse::<i32>().unwrap())
        .for_each(|n| *counts.entry(n).or_insert(0) += 1);

    let mut bottom_three: Vec<(i32, usize)> = counts.into_iter().collect();

    bottom_three.sort_by(|a, b| a.1.cmp(&b.1));

    let bottom_three = bottom_three.into_iter().take(3);

    let mut mult: i32 = 1;
    for (value, count) in bottom_three {
        mult = mult * value;
    }
    Some(mult)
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
