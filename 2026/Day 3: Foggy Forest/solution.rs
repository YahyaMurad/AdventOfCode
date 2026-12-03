use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    let grid: Vec<Vec<u8>> = input.lines().map(|l| l.as_bytes().to_vec()).collect();

    let mut count1 = 0;
    let mut count2 = 0;

    for r in 0..grid.len() {
        for c in 0..grid[r].len() {
            let mut ind = 1;

            while r + ind < grid.len() && c + ind < grid[0].len() {
                if grid[r][c] == b'#' && 
                    grid[r + ind][c] == b'#' &&
                    grid[r][c + ind] == b'#' &&
                    grid[r + ind][c + ind] == b'#' {
                    count1 += 1;
                }

                for k in 0..ind {
                    if grid[r][c + k] == b'#'
                        && grid[r + k][c + ind] == b'#'
                        && grid[r + ind][c + ind - k] == b'#'
                        && grid[r + ind - k][c] == b'#' {
                        count2 += 1;
                    }
                }

                ind += 1;
            }
        }
    }

    println!("Part 1: {}", count1);
    println!("Part 2: {}", count2);
}
