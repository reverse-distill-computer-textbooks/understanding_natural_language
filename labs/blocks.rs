//! Controlled-English blocks lab; not SHRDLU.
const COLORS: [&str; 3] = ["red", "red", "blue"];
const LOCATIONS: [&str; 3] = ["left", "right", "bench"];

fn interpret(state: &mut [usize; 3], command: &str) -> &'static str {
    let words: Vec<_> = command.split_whitespace().collect();
    let ["move", "the", color, "block", "to", "the", location] = words.as_slice() else {
        return "syntax";
    };
    let Some(dest) = LOCATIONS.iter().position(|x| x == location) else { return "syntax"; };
    if !COLORS.contains(color) {
        return "syntax";
    }
    let mut matches = (0..3).filter(|&i| COLORS[i] == *color && state[i] != dest);
    let Some(i) = matches.next() else { return "no referent"; };
    if matches.next().is_some() {
        return "ambiguous";
    }
    if dest != 2 && state.contains(&dest) {
        return "occupied";
    }
    state[i] = dest;
    "moved"
}

fn check() {
    let mut count = 0;
    for a in 0..3 {
        for b in 0..3 {
            for c in 0..3 {
                let state = [a, b, c];
                if (0..2).any(|x| state.iter().filter(|&&y| x == y).count() > 1) {
                    continue;
                }
                for (color, mask) in [("red", 3u32), ("blue", 4)] {
                    for (dest, place) in LOCATIONS.iter().enumerate() {
                        let present = state.iter().enumerate().fold(0, |acc, (i, &x)| {
                            acc | if x == dest { 1 << i } else { 0 }
                        });
                        let candidates = mask & !present;
                        let mut expected = state;
                        let status = match candidates.count_ones() {
                            0 => "no referent",
                            1 if dest < 2 && present != 0 => "occupied",
                            1 => {
                                expected[candidates.trailing_zeros() as usize] = dest;
                                "moved"
                            }
                            _ => "ambiguous",
                        };
                        let mut actual = state;
                        assert_eq!(interpret(&mut actual, &format!("move the {color} block to the {place}")), status);
                        assert_eq!(actual, expected);
                        count += 1;
                    }
                }
                let mut actual = state;
                assert_eq!(interpret(&mut actual, "move a blue block to the bench"), "syntax");
                assert_eq!(actual, state);
            }
        }
    }
    println!("passed {count} valid-world cases and syntax checks");
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--test") {
        check();
    } else {
        let mut state = [0, 2, 1];
        for command in ["move the red block to the right", "move the blue block to the bench",
                         "move the red block to the left", "move the blue block to the bench"] {
            let status = interpret(&mut state, command);
            println!("{status} {} {} {}", state[0], state[1], state[2]);
        }
    }
}
