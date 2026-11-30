use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").unwrap();
    let strs: Vec<&str> = input.split(" ").collect();
    let nums = strs.iter().map(|c| c.trim().parse::<i32>().unwrap());
    for c in nums.clone() {
        println!("{}", c);
    }
    let sum: i32 = nums.sum();
    println!("day 1 sum {}", sum);
}
