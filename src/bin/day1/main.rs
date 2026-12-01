use std::{collections::HashMap};

use aoc2026::reader::read_lines;

fn main() -> std::io::Result<()> {
    println!("part one: {}", mul_common("src/bin/day1/input.txt")?);
    println!("part two: {}", mul_uncommon("src/bin/day1/input.txt")?);
    Ok(())
}

fn mul_common(path: &str) -> std::io::Result<i32> {
    let mut scores = count_sorted(path)?;

    scores.reverse();

    Ok(scores[0].0 * scores[1].0 * scores[2].0)
}

fn mul_uncommon(path: &str) -> std::io::Result<i32> {
    let scores = count_sorted(path)?;

    Ok(scores[0].0 * scores[1].0 * scores[2].0)
}

fn count_sorted(path: &str) -> std::io::Result<Vec<(i32,i32)>> {
    let mut ids:HashMap<i32, i32> = HashMap::new();

    for line in read_lines(path)? {
        let line = line?;
        let id: i32 = line.parse::<i32>().expect("expected a number");
        ids.entry(id)
            .and_modify(|e| { *e += 1 })
            .or_insert(1);
    }

    let mut scores = ids.into_iter().collect::<Vec<_>>();
    scores.sort_by_key(|k|k.1);

    Ok(scores)
}

#[test]
fn sample1() {
    assert_eq!(
        mul_common("src/bin/day1/sample.txt").expect("could not read sample"),
        186276
    );
}

#[test]
fn sample2() {
    assert_eq!(
        mul_uncommon("src/bin/day1/sample.txt").expect("could not read sample"),
        193050
    );
}