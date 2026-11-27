use aoc2026::reader::read_lines;

fn main() -> std::io::Result<()> {
    println!("part one: {}", read_pass("src/bin/day0/input.txt")?);
    println!("part two: {}", read_pass_click("src/bin/day0/input.txt")?);
    Ok(())
}

fn read_pass(path: &str) -> std::io::Result<i32> {
    walk_lines(path, false)
}
fn read_pass_click(path: &str) -> std::io::Result<i32> {
    walk_lines(path, true)
}
fn walk_lines(path: &str, count: bool) -> std::io::Result<i32> {
    let mut dial = 50;
    let mut pass = 0;

    for line in read_lines(path)? {
        let line = line?;
        let (dir, amount) = line.split_at(1);
        let amount = amount.parse::<i32>().expect("expected a number");

        let (target, distance) = match dir {
            "L" => (-amount, if dial == 0 { 100 } else { dial }),
            "R" => (amount, 100 - dial),
            _ => panic!("unexpected direction: {dir}"),
        };

        if count && amount >= distance {
            pass += 1 + (amount - distance) / 100;
        }

        dial = (dial + target).rem_euclid(100);

        if !count && dial == 0 {
            pass += 1;
        }
    }

    Ok(pass)
}
#[test]
fn sample1() {
    assert_eq!(
        read_pass("src/bin/day0/sample.txt").expect("could not read sample"),
        3
    );
}

#[test]
fn sample2() {
    assert_eq!(
        read_pass_click("src/bin/day0/sample.txt").expect("could not read sample"),
        6
    );
}