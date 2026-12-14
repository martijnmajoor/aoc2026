use std::collections::HashMap;

fn main() -> std::io::Result<()> {
    println!("part one: {:?}", shovel("src/bin/day7/input.txt").expect("input should yield SHOVEL position"));
    println!("part two: {:?}", find("X", "src/bin/day7/input.txt").expect("input should yield X position"));
    Ok(())
}

fn shovel(path: &str) -> std::io::Result<(i32,i32)> {
    find("SHOVEL", path)
}

fn find(key: &str, path: &str) -> std::io::Result<(i32,i32)> {
    let mut pos = HashMap::new();
    let input = std::fs::read_to_string(path)?;

    for known in input.lines().filter(|l| l.contains(" at ")) {
        let instr:Vec<&str> = known.split(" ").collect();
        let coord:(i32,i32) = instr[3].split_once(",")
            .map(|v|(
                v.0.parse().expect("value should be an int"),
                v.1.parse().expect("value should be an int")
            ))
            .expect("coords should be mappable to ints");
        pos.insert(instr[0], coord);
    }

    loop {
        if pos.contains_key(key) {
            break;
        }
        
        for near in input.lines().filter(|l| l.contains(" from ")) {
            let instr:Vec<&str> = near.split(" ").collect();
            let Some(coords) = pos.get_key_value(instr[4]) else {
                continue
            };

            let offset:(i32,i32) = instr[2].split_once(",")
                .map(|v|(
                    v.0.parse().expect("value should be an int"),
                    v.1.parse().expect("value should be an int")
                ))
                .expect("offset should be mappable to ints");
            pos.insert(instr[0], (coords.1.0 + offset.0, coords.1.1 + offset.1));
        }

        for between in input.lines().filter(|l| l.contains(" between ")) {
            let instr:Vec<&str> = between.split(" ").collect();
            let Some(one) = pos.get_key_value(instr[3]) else {
                continue
            };
            let Some(other) = pos.get_key_value(instr[5]) else {
                continue
            };

            pos.insert(instr[0], (one.1.0 - (one.1.0 - other.1.0) /2, (one.1.1 - (one.1.1 - other.1.1) /2)));
        }
    }

    Ok(*pos.get(key).expect("collection should contain SHOVEL at this point"))
}

#[test]
fn Sample1() {
    assert_eq!(
        shovel("src/bin/day7/sample.txt").expect("could not read sample"),
        (10185,13797)
    );
}