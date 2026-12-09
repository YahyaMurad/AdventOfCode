use std::fs;

const DIRS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn connects(tile: char, dir: usize) -> bool {
    match tile {
        '|' => dir == 0 || dir == 1,
        '-' => dir == 2 || dir == 3,
        'F' => dir == 1 || dir == 3,
        '7' => dir == 1 || dir == 2,
        'L' => dir == 0 || dir == 3,
        'J' => dir == 0 || dir == 2,
        _ => false,
    }
}

fn classify(grid: &Vec<Vec<char>>, r: usize, c: usize, dir: usize) -> Option<bool> {
    let (dr, dc) = DIRS[dir];
    let nr = r as i32 + dr;
    let nc = c as i32 + dc;

    if nr >= grid.len() as i32 || nr < 0 || nc >= grid[0].len() as i32 || nc < 0 {
        return Some(false);
    }

    let neighbor = grid[nr as usize][nc as usize];
    
    if neighbor == '.' { return None; }
    if neighbor == '#' { return Some(false); }

    Some(connects(neighbor, dir ^ 1))

}

fn fits(tile: char, state: &[Option<bool>]) -> bool {
    for d in 0..4 {
        match state[d] {
            Some(false) if connects(tile, d) => return false,
            Some(true) if !connects(tile, d) => return false,
            _ => {}
        }
    }
    true
}

fn base_time(tile: char) -> u64 {
    match tile {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("failed to read input.txt");
    let mut grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();

    loop {
        let mut changed = false;

        for r in 0..grid.len() {
            for c in 0..grid[r].len() {
                if grid[r][c] != '.' {
                    continue;
                }
                
                let state: Vec<Option<bool>> = (0..4)
                    .map(|dir| classify(&grid, r, c, dir))
                    .collect();

                let candidates: Vec<char> = ['|', '-', 'F', '7', 'L', 'J']
                    .into_iter()
                    .filter(|&t| fits(t, &state))
                    .collect();

                if candidates.len() == 1 {
                    changed = true;
                    grid[r][c] = candidates[0];
                }
            }
        }

        if !changed { break; }
    }

    let mut total: u64 = 0;

    for r in 0..grid.len() {
        for c in 0..grid[r].len() {
            if grid[r][c] == '.' || grid[r][c] == '#' { continue; }

            let base = base_time(grid[r][c]);

            total += base * (1 + r as u64 + 1000 * c as u64);
        }
    }

    println!("Part 1: {}", total);
}