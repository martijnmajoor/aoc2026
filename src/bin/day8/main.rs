use std::fs;

use regex::Regex;

fn main() -> std::io::Result<()> {
    println!("part one: {:?}", find_pass("src/bin/day8/input.txt").expect("input should yield password"));
    Ok(())
}

fn find_pass(path: &str) -> std::io::Result<String> {
    let re = Regex::new("Seed: ([a-z]+)\n.*start: ([0-9]+)\n.*length: ([0-9]+)").expect("regex should compile");
    let lines = fs::read_to_string(path).expect("input file should contain password parameters");
    let instr = re.captures(&lines).expect("input should contain instructions");
    let seed = instr.get(1).expect("instruction should contain seed").as_str();
    let pos:usize = instr.get(2).expect("instruction should contain password pos").as_str().parse::<usize>().expect("value should be an int");
    let size:usize = instr.get(3).expect("instruction should contain password size").as_str().parse().expect("value should be an int");
    let mut step = 0;

    let mut pass = seed.to_owned();

    let mut limit = pass.len();
    while limit < pos + size {
        step += 1;
        limit += step;

        let s:String = pass.chars().take(step).collect();
        pass.extend(s.chars().rev());
        pass = pass.split_off(1);
    }
    
    let parts = pass.split_at(pos - (step +1));
    let s:String = parts.1.chars().take(size).collect();
    Ok(s)
}

#[test]
fn sample1() {
    assert_eq!(
        find_pass("src/bin/day8/sample.txt").expect("could not read sample"),
        "dceacbed"
    );
}