use std::{collections::HashSet, fs};

fn main() -> std::io::Result<()> {
    println!("part one: {}", sum_numbers(&buttons("src/bin/day5/input.txt")?));
    println!("part two: {}", sum_numbers_endless(&buttons("src/bin/day5/input.txt")?));
    Ok(())
}

fn sum_numbers(buttons: &Vec<String>) -> i32 {
    let mut known:HashSet<i32> = HashSet::from([0]);

    for _ in 0..3 {
        let modified = press(&known, &buttons);
        known.extend(modified);
    }

    known.iter().sum()
}

fn sum_numbers_endless(buttons: &Vec<String>) -> i32 {
    let mut known:HashSet<i32> = HashSet::from([0]);

    loop {
        let modified:HashSet<i32> = press(&known, &buttons).iter()
            .filter(|&&i|i <= 9999).copied().collect();

        if modified.difference(&known).next().is_none() {
            break;
        }

        known.extend(modified);
    }

    known.iter().sum()
}

fn buttons(path: &str) -> std::io::Result<Vec<String>> {
    Ok(fs::read_to_string(path)?.split("] ").map(|s|s.replace("[", "").replace("]", "")).collect())
}

fn press(known: &HashSet<i32>, buttons: &Vec<String>) -> HashSet<i32> {
    let mut modified:HashSet<i32> = HashSet::new();
    
    for i in known.iter() {
        for btn in buttons {
            if btn == "oct" {
                modified.insert(format!("{:o}", i).parse().expect("should be an int"));
            } else if btn == "bksp" {
                let mut val = i.to_string();
                val.pop();
                
                if *i > 9 {
                    modified.insert(val.parse().expect("should be an int"));
                }
            } else if btn.contains("->") {
                let (from, to) = btn.split_once("->").expect("should contain '->' separator");
                modified.insert(i.to_string().replace(from, to).parse().expect("should be an int"));
            } else if btn.starts_with("/") {
                let val: i32 = btn.replace("/", "").parse().expect("should be an int");
                modified.insert(i / val);
            } else if btn.starts_with("*") {
                let val: i32 = btn.replace("*", "").parse().expect("should be an int");
                modified.insert(i * val);
            } else {
                modified.insert(i *10 + btn.parse::<i32>().expect("should be an int"));
            }
        }
    }
    modified
}

#[test]
fn sample1() {
    assert_eq!(
        sum_numbers(&buttons("src/bin/day5/sample.txt").expect("could not read sample")),
        4268
    );
}
#[test]
fn sample2() {
    assert_eq!(
        sum_numbers_endless(&buttons("src/bin/day5/sample.txt").expect("could not read sample")),
        35332647
    );
}