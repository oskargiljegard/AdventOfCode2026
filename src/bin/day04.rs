use std::fs;


fn main() {
    let input_raw = fs::read_to_string("inputs/day04.txt").unwrap();
    let input_str = input_raw.trim();
    let input: Vec<Vec<char>> = input_str.lines().map(|l| l.chars().collect()).collect();

    // can I chop it in 1? check overlap. If not, try chop it in 2 long segments, check overlap.

    let mut sum = 0;
    for row in input.clone() {
        let code = get_best_code(row);
        println!("{code:?}");
        sum += code.len();
    }
    println!("{sum}");

    // Part 2

    let big_row: Vec<char> = input.into_iter().flatten().collect();
    let big_code = get_best_code(big_row);
    let big_len = big_code.len();
    println!("{big_len}");
}

fn get_best_code(row: Vec<char>) -> Vec<char> {
    for c_size in 1..row.len()+1 {
        let code = test_code_len(row.clone(), c_size);
        if code == None {
            continue;
        }
        return code.unwrap();
    };
    println!("Failed to get code for {row:?}");
    panic!("Should not be possible")
}

fn test_code_len(row: Vec<char>, c_size: usize) -> Option<Vec<char>> {
    let mut code: Vec<char> = vec!['?'; c_size];
    let chunks = row.chunks(c_size);
    for chunk in chunks {
        for (i, c) in chunk.iter().enumerate() {
            if *c == '?' { continue; } // c can be anything
            if code[i] == *c { continue; } // c is already the same
            if code[i] != '?' {
                //println!("Not possible");
                return None;
            }
            code[i] = *c;
        }
    }
    //println!("{code:?}");
    return Some(code);
}
