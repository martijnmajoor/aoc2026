use std::{fs};
use aoc2026::reader::read_lines;

fn main() -> std::io::Result<()> {
    println!("part one: {}", barcodes("src/bin/day4/input.txt")?);
    println!("part two: {}", shortest(&trim("src/bin/day4/input.txt")?));
    Ok(())
}

fn barcodes(path: &str) -> std::io::Result<usize> {
    let mut sum = 0;

    for line in read_lines(path)? {
        let pattern = line?;
        
        sum += shortest(&pattern);
    }
    Ok(sum)
}
fn shortest(pattern: &str) -> usize {
    let mut len = pattern.len();

    for n in 1..len {
        let mut instr = vec!['?'; n];

        if pattern.chars().enumerate().filter(|&(_, ch)| ch != '?').all(|(i, ch)| {
            let known = instr[i % n];

            if known != '?' && known != ch {
                return false;
            }
            instr[i % n] = ch;
            true
        }) {
            len = n;
            return len
        }
    }

    len
}
fn trim(path: &str) -> std::io::Result<String> {
    Ok(fs::read_to_string(path)?.replace("\n", ""))
}

#[test]
fn sample1() {
    assert_eq!(
        barcodes("src/bin/day4/sample.txt").expect("could not read sample"),
        16
    );
}

#[test]
fn sample2() {
    assert_eq!(
        shortest(&trim("src/bin/day4/sample2.txt").expect("could not trim barcode lines")),
        16
    );
}