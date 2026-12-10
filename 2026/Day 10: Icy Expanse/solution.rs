use std::fs;
use std::collections::{HashSet, VecDeque};

type Pos = (usize, usize);
const DIRS: [(isize, isize); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

#[derive(Debug)]
struct Region {
    grid: Vec<Vec<u8>>,
    robots: Vec<Pos>,
}

impl Region {
    fn parse(lines: &[&str]) -> Self {
        let grid: Vec<Vec<u8>> = lines.iter().map(|l| l.as_bytes().to_vec()).collect();
        let mut robots = Vec::new();
        let mut shelters = Vec::new();

        for (r, row) in grid.iter().enumerate() {
            for (c, &cell) in row.iter().enumerate() {
                match cell {
                    b'@' => robots.push((r, c)),
                    b'S' => shelters.push((r, c)),
                    _ => {}
                }
            }
        }

        Region { grid, robots }
    }
}

fn parse(input: &str) -> Vec<Region> {
    let lines: Vec<&str> = input.lines().map(str::trim).collect();
    lines
        .split(|line| line.is_empty())
        .filter(|block| !block.is_empty())
        .map(Region::parse)
        .collect()
}

fn solve(region: &Region) -> u64 {
    let mut total = 0;

    for robot in &region.robots {
        let &(r, c) = robot;
        let mut vis = vec![vec![false; region.grid[0].len()]; region.grid.len()];
        let mut q = VecDeque::new();

        vis[r][c] = true;
        q.push_back((r, c, 0));
        
        while let Some((row, col, dist)) = q.pop_front() {
            if region.grid[row][col] == b'S' {
                total += dist;
                break;
            }

            for (dr, dc) in DIRS {
                let (Some(nr), Some(nc)) = (row.checked_add_signed(dr), col.checked_add_signed(dc)) else { continue; };

                if nr >= region.grid.len() || nc >= region.grid[0].len() {
                    continue;
                }

                if region.grid[nr][nc] == b'#' || vis[nr][nc] {
                    continue;
                }

                vis[nr][nc] = true;
                q.push_back((nr, nc, dist + 1));

            }
        }
    }

    total
}

fn step(region: &Region, (r, c): Pos, dr: isize, dc: isize) -> Pos {
    match (r.checked_add_signed(dr), c.checked_add_signed(dc)) {
        (Some(nr), Some(nc))
            if nr < region.grid.len()
                && nc < region.grid[0].len()
                && region.grid[nr][nc] != b'#' =>
            {
                (nr, nc)
            }
        _ => (r, c)
    }
}

fn solve_joint(region: &Region) -> u64 {
    let mut vis = HashSet::new();
    let mut q = VecDeque::new();

    vis.insert(region.robots.clone());
    q.push_back((region.robots.clone(), 0));
    
    while let Some((state, dist)) = q.pop_front() {
        if state.iter().all(|&(r, c)| region.grid[r][c] == b'S') {
            return dist;
        }

        for (dr, dc) in DIRS {
            let next: Vec<Pos> = state
                .iter()
                .map(|&pos| step(region, pos, dr, dc))
                .collect();

            if vis.insert(next.clone()) {
                q.push_back((next, dist + 1));
            }
        }
    }

    panic!("no solution for this region");
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    let regions = parse(&input);
    
    let mut product: u128 = 1;
    // let mut product_2: u128 = 1;
    
    for region in &regions {
        let total = solve(region);
        // let total_2 = solve_joint(region);

        product = product.checked_mul(u128::from(total)).expect("product overflowed u128");
        // product_2 = product_2.checked_mul(u128::from(total_2)).expect("product overflow u128");
    }

    println!("Part 1: {}", product);
    // println!("Part 2: {}", product_2);
}