use std::fs;
use std::collections::HashMap;


fn distance(program: &[char]) -> usize {
    let fixed = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut prev = 'r';
    let mut total = 0;


    for &to in program {
        let from_index = fixed.iter().position(|&x| x == prev).unwrap();
        let to_index = fixed.iter().position(|&x| x == to).unwrap();

        if to_index > from_index {
            total += to_index - from_index;
        } else {
            total += fixed.len() - from_index + to_index;
        }
        prev = to;
    }

    total
}


fn main() {
    let input = fs::read_to_string("input.txt").expect("failed to read");
    let chars: Vec<char> = input.trim().chars().collect();

    println!("Part 1: {}", distance(&chars));

    let mut counts = HashMap::new();
    for &c in &chars {
        *counts.entry(c).or_insert(0) += 1;
    }

    let mut res: Vec<char> = Vec::new();

    for c in ['r', 'v', 'b', 'g', 'y', 'o'] {
        res.extend(std::iter::repeat_n(c, counts.get(&c).copied().unwrap_or(0)));
    }

    println!("Part 2: {}", distance(&res));
}