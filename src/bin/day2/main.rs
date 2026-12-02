use std::fs;

fn main() -> std::io::Result<()> {
    let input = fs::read_to_string("src/bin/day2/input.txt").expect("could not read input");
    println!("part one: {}", travel(&input));
    Ok(())
}

fn travel(program: &str) -> usize {
    let pattern = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut pos = 0;
    let mut distance = 0;

    for ch in program.trim().chars() {
        let idx = pattern.iter().position(|x| x == &ch)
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