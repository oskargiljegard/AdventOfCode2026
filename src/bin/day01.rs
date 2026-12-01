use std::fs;
use std::collections::btree_map::BTreeMap;

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").unwrap();
    //let strs: Vec<&str> = input.split("\n").collect();
    let strs: Vec<&str> = input.lines().collect();
    let nums = strs.iter().map(|c| c.trim().parse::<i32>().unwrap());


    let mut count = BTreeMap::new();

    for n in nums.clone() {
        //println!("{}", n);
        *count.entry(n).or_insert(0) += 1;
    }
    //let sum: i32 = nums.sum();
    //println!("day 1 sum {}", sum);
    println!("Occurrences");
    for (char, count) in &count {
        //println!("{char}: {count}");
    }

    let mut v: Vec<(i32, i32)> = count.clone().into_iter().collect();
    v.sort_by(|i1, i2| i1.1.cmp(&i2.clone().1.clone()));
    v.reverse();

    println!("Sorted");
    for (char, count) in v.clone() {
        //println!("{char}: {count}");
    }

    let best = v.iter().take(3).map(|(n, occ)| n);
    let prod = best.fold(1, |acc, n| acc*n);

    println!("{prod}");

    v.reverse();

    let lowprod = v.iter().take(3).map(|(n, occ)| n).fold(1, |acc, n| acc*n);
    println!("{lowprod}");


    // 186276

}
