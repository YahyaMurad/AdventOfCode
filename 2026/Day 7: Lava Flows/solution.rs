use std::fs;
use std::collections::HashMap;


enum Rule {
    Coord { x: i64, y: i64 },
    Between { n1: String, n2: String },
    Dist { x: i64, y: i64, from: String }
}

fn resolve(
    name: &str,
    rules: &HashMap<String, Rule>,
    cache: &mut HashMap<String, (i64, i64)>,
) -> (i64, i64) {
    if let Some(r) = cache.get(name) {
        return *r;
    }

    let rule = rules.get(name).unwrap_or_else(|| panic!("no rule for {}", name));
    let res = match rule {
        Rule::Coord { x, y } => {
            (*x, *y)
        }
        Rule::Between { n1, n2 } => {
            let (x1, y1) = resolve(n1, rules, cache);
            let (x2, y2) = resolve(n2, rules, cache);

            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
        Rule::Dist { x, y, from } => {
            let (fx, fy) = resolve(from, rules, cache);

            (fx + x, fy + y)
        }
    };

    cache.insert(name.to_string(), res);

    res
}


fn main() {
    let input = fs::read_to_string("input.txt").expect("can't read input");
    let mut h = HashMap::new();

    for line in input.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if line.contains("between") {
            let [key, _, _, n1, _, n2] = words.as_slice() else {
                panic!("Incorrect Length")
            };

            h.insert(key.to_string(), Rule::Between{n1: n1.to_string(), n2: n2.to_string()});

        } else if line.contains("at") {
            let [key, _, _, coord] = words.as_slice() else {
                panic!("Incorrect Length")
            };

            let Some((x, y)) = coord.split_once(',') else {
                panic!("Incorrect Length")
            };

            h.insert(key.to_string(), Rule::Coord{x: x.parse().unwrap(), y: y.parse().unwrap()});
        } else if line.contains("from") {
            let [key, _, coord, _, from] = words.as_slice() else {
                panic!("Incorrect Length")
            };

            let Some((x, y)) = coord.split_once(',') else {
                panic!("Incorrect Length")
            };

            h.insert(key.to_string(), Rule::Dist{ 
                x: x.parse().unwrap(),
                y: y.parse().unwrap(),
                from: from.to_string()
            });
        } else {
            panic!("Unexpected: {}", line);
        }
    }

    
    let mut cache = HashMap::new();
    let (mut x, mut y) = resolve("SHOVEL", &h, &mut cache);
    println!("Part 1: {x},{y}");


    // (x, y) = resolve("X", &h, &mut cache);
    // println!("Part 2: {x},{y}");
}