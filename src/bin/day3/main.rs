use std::collections::{HashSet};

use aoc2026::reader::read_lines;

fn main() -> std::io::Result<()> {
    println!("part one: {}", squares("src/bin/day3/input.txt")?);
    Ok(())
}

fn squares(path: &str) -> std::io::Result<i32> {
    let mut coords:HashSet<(i32, i32)> = HashSet::new();

    let mut y = 0;
    for line in read_lines(path)? {
        let mut x = 0;
        for ch in line?.trim().chars() {
            if ch == '#' {
                coords.insert((x, y));
            }
            x += 1;
        }
        y += 1;
    }

    let mut count = 0;
    for tl in coords.iter() {
        for tr in coords.iter().filter(|cc|cc.0 > tl.0 && cc.1 == tl.1) {
            let dist = tr.0 - tl.0;
            let bl = coords.iter()
                .filter(|cc|cc != &tr)
                .find(|cc|cc.0 == tl.0 && cc.1 == tl.1 + dist);
            let br = coords.iter()
                .filter(|cc|cc != &tr)
                .find(|cc|cc.0 == tl.0 + dist && cc.1 == tl.1 + dist);

            if bl.is_some() && br.is_some() {
                count += 1;
            }
        }
    }
    Ok(count)
}

#[test]
fn sample1() {
    assert_eq!(
        squares("src/bin/day3/sample1.txt").expect("could not read sample"),
        1
    );
}
#[test]
fn sample2() {
    assert_eq!(
        squares("src/bin/day3/sample2.txt").expect("could not read sample"),
        2
    );
}
#[test]
fn sample3() {
    assert_eq!(
        squares("src/bin/day3/sample3.txt").expect("could not read sample"),
        5
    );
}
#[test]
fn sample4() {
    assert_eq!(
        squares("src/bin/day3/sample4.txt").expect("could not read sample"),
        30
    );
}