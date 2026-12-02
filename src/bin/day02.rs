use std::fs;
use std::collections::btree_map::BTreeMap;

fn main() {
    let positions = "roygbv";
    let input = "r".to_owned() + &fs::read_to_string("inputs/day02.txt").unwrap().trim();
    //let input = "r".to_owned() + "rybryb";
    let chars: Vec<_> = input.chars().collect();

    //println!("start");
    for c in chars.clone() {
        //println!("{}", c);
    }
    //println!("end");

    let pairs = chars.iter().zip(chars.iter().skip(1));
    let dists = pairs.map(|(from, to)| {
        let fp: i32 = positions.chars().position(|c| c == *from).unwrap().try_into().unwrap();
        let tp: i32 = positions.chars().position(|c| c == *to).unwrap().try_into().unwrap();
        return ((tp-fp-1).rem_euclid(6))+1;
    });
    //let pairs = chars.clone().zip(chars.drop(1));


    for d in dists.clone() {
        //println!("{}", d);
    }

    println!("{}", dists.sum::<i32>());

    //// part 2

    let mut counts = BTreeMap::new();
    for c in chars.clone().into_iter().skip(1) {
        *counts.entry(c).or_insert(0) += 1;
    }


    let mut pos = 0;
    let mut total_dist = 0;
    let mut seq = "";


    loop {
        println!("Starting step, at {}", pos);
        let combined = positions.to_owned() + positions + positions;
        let options: String = combined.chars().rev().skip(5-pos).take(6).collect();
        println!("options are {}", options);
        let best_opt = options.clone().chars().position(|c| {
            let opt_count = counts.get(&c);
            match opt_count {
                None => false,
                Some(count) => if *count > 0 { true } else { false }
            }
        });
        //println!("{:?}", best_opt);
        if best_opt == None {
            break;
        }
        let best_c = options.clone().chars().nth(best_opt.expect("should break here")).unwrap();
        println!("to {}", best_c);
        *counts.entry(best_c).or_insert(0) -= 1;

        let best_pos: i32 = positions.chars().position(|c| c == best_c).unwrap().try_into().unwrap();
        let dist = ((((best_pos as i32) - (pos as i32)) as i32) - 1).rem_euclid(6) + 1;
        println!("{}", dist);
        total_dist += dist;

        pos = best_pos as usize;
    }

    println!("{}", total_dist);


    
}
