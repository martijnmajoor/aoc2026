use std::collections::{HashMap, HashSet, VecDeque};

use aoc2026::reader::read_lines;

fn main() -> std::io::Result<()> {
    println!("part one: {}", center("src/bin/day6/input.txt")?);
    Ok(())
}

fn center(path: &str) -> std::io::Result<i32> {
    let mut lights:HashMap<i32, HashSet<i32>> = HashMap::new();

    for line in read_lines(path)? {
        let line = line?;
        let (id,conn) = line.split_once("-").expect("should have split char");
        let id:i32 = id.parse().expect("should be an int");
        
        for cc in conn.split(",").map(|i|i.parse().expect("should be an int")) {
            lights.entry(id).or_default().insert(cc);
            lights.entry(cc).or_default().insert(id);
        }
    }

    Ok(
        lights
            .keys()
            .copied()
            .min_by_key(|&start| {
                // And now you know what breadth-first search (BFS) is
                let mut dist: HashMap<i32, usize> = HashMap::from([(start, 0)]);
                let mut queue = VecDeque::from([start]);
                while let Some(cur) = queue.pop_front() {
                    let d = dist[&cur];
                    for &next in &lights[&cur] {
                        if !dist.contains_key(&next) {
                            dist.insert(next, d + 1);
                            queue.push_back(next);
                        }
                    }
                }
                dist.values().copied().max().expect("should have at least one light")
            })
            .expect("should return a min value")
        )
}

#[test]
fn sample1() {
    assert_eq!(
        center("src/bin/day6/sample.txt").expect("could not read sample"),
        6
    );
}