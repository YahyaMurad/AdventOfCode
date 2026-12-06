use std::fs;
use std::collections::{HashMap, VecDeque};

fn bfs(hash: &HashMap<u32, Vec<u32>>, sources: &[u32]) -> HashMap<u32, u32> {
    let mut q: VecDeque<u32> = VecDeque::new();
    let mut h: HashMap<u32, u32> = HashMap::new();

    for s in sources {
        h.insert(*s, 0);
        q.push_back(*s);
    }

    while let Some(cur) = q.pop_front() {
        let dist = h[&cur];
        for n in &hash[&cur] {
            if !h.contains_key(n) {
                h.insert(*n, dist + 1);
                q.push_back(*n);
            }
        }
    }
    h
}

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    let manual: Vec<(u32, Vec<u32>)> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let (id, rest) = line.trim().split_once('-').unwrap();
            let neighbors = rest.split(',').map(|n| n.trim().parse().unwrap()).collect();
            (id.trim().parse().unwrap(), neighbors)
        })
        .collect();

    let mut hash: HashMap<u32, Vec<u32>> = HashMap::new();

    for (id, neighbors) in &manual {
        for n in neighbors {
            hash.entry(*id).or_default().push(*n);
            hash.entry(*n).or_default().push(*id);
        }
    }

    let corners: Vec<u32> = hash
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect();

    let h = bfs(&hash, &corners);
    let middle = h.iter().max_by_key(|(_, d)| **d).map(|(id, _)| *id).unwrap();

    println!("Part 1: {middle}");

    let a = corners[0];
    let d_a = bfs(&hash, &[a]);

    let b = *corners
        .iter()
        .filter(|c| **c != a)
        .min_by_key(|c| d_a[*c])
        .unwrap();

    let side = d_a[&b];
    let d_b = bfs(&hash, &[b]);

    let mut pos: HashMap<u32, (i32, i32)> = HashMap::new();

    for (id, da) in &d_a {
        let db = d_b[id];
        let y = (*da as i32 + db as i32 - side as i32) / 2;
        let x = *da as i32 - y;
        pos.insert(*id, (x, y));
    }

    let targets = [(1u32, (47, 30)), (2, (29, 59)), (3, (56, 35))];

    let transforms: [fn((i32, i32)) -> (i32, i32); 8] = [
        |(x, y)| (x, y),
        |(x, y)| (-x, y),
        |(x, y)| (x, -y),
        |(x, y)| (-x, -y),
        |(x, y)| (y, x),
        |(x, y)| (-y, x),
        |(x, y)| (y, -x),
        |(x, y)| (-y, -x),
    ];

    let mut found = None;
    for t in transforms {
        let p1 = t(pos[&targets[0].0]);
        let shift = (targets[0].1 .0 - p1.0, targets[0].1 .1 - p1.1);

        let ok = targets.iter().all(|(id, target)| {
            let p = t(pos[id]);
            (p.0 + shift.0, p.1 + shift.1) == *target
        });

        if ok {
            found = Some((t, shift));
            break;
        }
    }
    let (t, shift) = found.unwrap();

    let p = t(pos[&2026]);
    let result = (p.0 + shift.0, p.1 + shift.1);
    println!("Part 2: {},{}", result.0, result.1);
}