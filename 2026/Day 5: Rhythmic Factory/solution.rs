use std::collections::{HashSet, VecDeque};
use std::fs;

#[derive(Debug)]
enum Token {
    Oct,
    Bksp,
    Num(String),
    Mul(u64),
    Div(u64),
    Replace(String, String),
}

fn parse_token(raw: &str) -> Token {
    let s = raw.trim_start_matches('[').trim_end_matches(']');

    match s {
        "oct" => Token::Oct,
        "bksp" => Token::Bksp,
        _ => {
            if let Some((from, to)) = s.split_once("->") {
                Token::Replace(from.to_string(), to.to_string())
            } else if let Some(n) = s.strip_prefix('*') {
                Token::Mul(n.parse().expect("bad multiplier"))
            } else if let Some(n) = s.strip_prefix('/') {
                Token::Div(n.parse().expect("bad divisor"))
            } else {
                Token::Num(s.to_string())
            }
        }
    }
}

fn press(screen: u64, button: &Token) -> u64 {
    match button {
        Token::Bksp => screen / 10,
        Token::Oct => format!("{screen:o}").parse().expect("bad octal"),
        Token::Mul(n) => screen * n,
        Token::Div(n) => screen / n,
        Token::Num(digits) => format!("{screen}{digits}").parse().expect("bad number"),
        Token::Replace(from, to) => screen
            .to_string()
            .replace(from, to)
            .parse()
            .expect("bad replacement"),
    }
}

fn part1(tokens: &[Token]) -> u64 {
    let mut nums = HashSet::from([0]);

    for i in tokens {
        let curr_i = press(0, i);
        nums.insert(curr_i);

        for j in tokens {
            let curr_j = press(curr_i, j);
            nums.insert(curr_j);

            for k in tokens {
                nums.insert(press(curr_j, k));
            }
        }
    }

    nums.iter().sum()
}

fn part2(tokens: &[Token]) -> u64 {
    let mut seen = HashSet::from([0]);
    let mut queue = VecDeque::from([0]);

    while let Some(screen) = queue.pop_front() {
        for button in tokens {
            let next = press(screen, button);

            if next <= 9999 && seen.insert(next) {
                queue.push_back(next);
            }
        }
    }

    seen.iter().sum()
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("can't read input.txt");
    let tokens: Vec<Token> = input.split_whitespace().map(parse_token).collect();

    println!("Part 1: {}", part1(&tokens));
    println!("Part 2: {}", part2(&tokens));
}