use aoc2026::reader::read_lines;

fn main() -> std::io::Result<()> {
    println!("part one: {}", barcodes("src/bin/day4/input.txt")?);
    Ok(())
}

fn barcodes(path: &str) -> std::io::Result<usize> {
    let mut sum = 0;

    for line in read_lines(path)? {
        let pattern = line?;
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
                break;
            }
        }
        sum += len;
    }
    Ok(sum)
}

#[test]
fn sample1() {
    assert_eq!(
        barcodes("src/bin/day4/sample.txt").expect("could not read sample"),
        16
    );
}