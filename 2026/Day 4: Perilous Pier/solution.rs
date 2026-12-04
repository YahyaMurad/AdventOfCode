use std::fs;

fn works(barcode: &[u8], k: usize) -> bool {
    let mut slots = vec![b'?'; k];

    for (i, &color) in barcode.iter().enumerate() {
        if color != b'?' {
            if slots[i % k] != color && slots[i % k] != b'?' {
                return false;
            }
            slots[i % k] = color;
        }
    }

    true
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("could not read input.txt");

    let barcodes: Vec<&[u8]> = input
        .lines()
        .map(|line| line.trim().as_bytes())
        .filter(|line| !line.is_empty())
        .collect();

    let mut total = 0;

    for barcode in &barcodes {
        let mut k = 1;

        while !works(barcode, k) {
            k += 1;
        }

        total += k;
    }

    println!("Part 1: {}", total);

    let giant: Vec<u8> = barcodes.concat();

    let mut k = 1;

    while !works(&giant, k) {
        k += 1;
    }

    println!("Part 2: {}", k);
}