use std::fs;
use std::collections::HashMap;

fn main() {
    let input = fs::read_to_string("input.txt").expect("failed to read");

    let numbers: Vec<i64> = input
        .lines()
        .map(|line| line.trim().parse().expect("invalid"))
        .collect();

    let mut counts = HashMap::new();

    for n in &numbers {
        let count = counts.entry(n).or_insert(0);
        *count += 1;
    }

    let mut sorted: Vec<(&&i64, &i32)> = counts.iter().collect();

    sorted.sort_by(|a, b| b.1.cmp(a.1));
    
    let top_3_mul: i64 = sorted.iter().take(3).map(|pair| *pair.0).product();

    println!("Part 1: {}", top_3_mul);

    let bottom_3_mul: i64 = sorted.iter().rev().take(3).map(|pair| *pair.0).product();

    println!("Part 2: {}", bottom_3_mul);
}