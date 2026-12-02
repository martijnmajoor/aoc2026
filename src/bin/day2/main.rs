use std::{array, fs};

const PATTERN:[char;6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() -> std::io::Result<()> {
    let input = fs::read_to_string("src/bin/day2/input.txt").expect("could not read input");
    println!("part one: {}", travel(&input));
    println!("part two: {}", travel(&rearrange(&input)));
    Ok(())
}

fn travel(program: &str) -> usize {
    let mut pos = 0;
    let mut distance = 0;

    for ch in program.trim().chars() {
        let idx = PATTERN.iter().position(|x| x == &ch)
            .expect("waypoint not found");

        if idx < pos {
            distance += 6 - (pos - idx);
            pos = idx;
        } else if idx == pos {
            distance += 6;
        } else {
            distance += idx - pos;
            pos = idx;
        }
    }

    distance
}

fn rearrange(program: &str) -> String {
    let mut sorted:[String; 6] = array::repeat(String::new());

    for ch in program.trim().chars() {
        let idx = PATTERN.iter().position(|x| x == &ch)
            .expect("waypoint not found");

        sorted[idx].push(ch);
    }

    sorted.reverse();

    // works provided there's always at least one R instruction in the program
    let (last, rest) = sorted.split_last().expect("sorted should have exactly 6 items");
    format!("{}{}", last, rest.concat())
}

#[test]
fn sample1() {
    assert_eq!(
        travel("roygbv"),
        11
    );
}

#[test]
fn sample2() {
    assert_eq!(
        travel("vbgyor"),
        30
    );
}

#[test]
fn sample3() {
    assert_eq!(
        travel("vvvvvv"),
        35
    );
}

#[test]
fn sample4() {
    assert_eq!(
        travel(&rearrange("rybryb")),
        32
    );
}

#[test]
fn sample5() {
    assert_eq!(
        travel(&rearrange("vrvbvg")),
        33
    );
}

#[test]
fn sample6() {
    assert_eq!(
        travel(&rearrange("groovyyoyo")),
        55
    );
}

#[test]
fn sample7() {
    assert_eq!(
        travel(&rearrange("roygbvroygbvroygbv")),
        103
    );
}