use std::fs;

fn letter_at(seed: &[u8], mut p: u64) -> char {
    let len = seed.len() as u64;

    while p >= len {
        let k = p - len;
        let n = ((8 * k + 1).isqrt() - 1) / 2 + 1; 
        let offset = k - n * (n - 1) / 2;         
        p = 2 * n - 2 - offset;                   
    }

    seed[p as usize] as char
}

fn password(seed: &[u8], start: u64, length: u64) -> String {
    (start..start + length).map(|p| letter_at(seed, p)).collect()
}

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    let mut values = input
        .lines()
        .map(|line| line.split_once(':').unwrap().1.trim());

    let seed = values.next().unwrap().as_bytes();
    let start: u64 = values.next().unwrap().parse::<u64>().unwrap() - 1;
    let length: u64 = values.next().unwrap().parse().unwrap();

    println!("Part 1: {}", password(seed, start, length));
    println!("Part 2: {}", password(seed, start + 100_000_000_000_000, length));
}
