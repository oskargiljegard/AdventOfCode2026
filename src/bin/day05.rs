use std::fs;
use regex::Regex;
use std::collections::HashSet;

#[derive(Debug)]
enum Btn {
    Append { c: char },
    Times { n: i32 },
    Divide { n: i32 },
    Replace { from: char, to: char },
    Oct,
    Bksp,
}

fn main() {
    let input_raw = fs::read_to_string("inputs/day05.txt").unwrap();
    let parts: Vec<&str> = input_raw.split(" ").collect();
    println!("{parts:?}");
    let btns: Vec<Btn> = parts.iter().map(|i| parse_btn(i).unwrap()).collect();
    println!("{btns:?}");

    let res = apply(apply(3, &Btn::Bksp), &Btn::Bksp);
    println!("{res}");

    let mut set = HashSet::new();
    set.insert(0);
    println!("{set:?}");

    for iteration in 1..=3 {
        let set_copy = set.clone();
        // First iteration
        for btn in &btns {
            for num in &set_copy {
                let new_num = apply(*num, btn);
                set.insert(new_num);
            }
        }
        println!("{iteration}: {set:?}");
    }

    let sum: i32 = set.iter().sum();
    println!("Part 1: {sum}");

    
    for iteration in 1..=1000 {
        let mut did_add = false;
        let set_copy = set.clone();
        // First iteration
        for btn in &btns {
            for num in &set_copy {
                let new_num = apply(*num, btn);
                if new_num <= 9999 && !set_copy.contains(&new_num) {
                    set.insert(new_num);
                    did_add = true;
                }
            }
        }
        if !did_add { break; };
        println!("{iteration}");
    }

    let sum: i32 = set.iter().sum();
    println!("Part 2: {sum}");
}

fn apply(num: i32, btn: &Btn) -> i32 {
    return match btn {
        Btn::Append { c } => { num * 10 + c.to_string().parse::<i32>().unwrap() }
        Btn::Times { n } => { num * n }
        Btn::Divide { n } => { num / n }
        Btn::Replace { from, to } => { num.to_string().replace(&from.to_string(), &to.to_string()).parse::<i32>().unwrap() }
        Btn::Oct => { format!("{num:o}").parse::<i32>().unwrap() }
        Btn::Bksp => { 
            let s = num.to_string();
            if s.len() == 1 { return 0 };
            let left = s.chars().take(s.len()-1);
            return left.collect::<String>().parse::<i32>().unwrap();
        }
    }
}


fn parse_btn(input: &str) -> Option<Btn> {
    if let Some(btn) = parse_append(input) { return Some(btn) };
    if let Some(btn) = parse_times(input) { return Some(btn) };
    if let Some(btn) = parse_divide(input) { return Some(btn) };
    if let Some(btn) = parse_replace(input) { return Some(btn) };
    if let Some(btn) = parse_oct(input) { return Some(btn) };
    if let Some(btn) = parse_bksp(input) { return Some(btn) };
    return None;
}

fn parse_append(input: &str) -> Option<Btn> {
    let re = Regex::new(r"\[(?<c>\d)\]").unwrap();
    let Some(caps) = re.captures(input) else { return None };
    let c = &caps["c"].chars().next().unwrap();
    let output = Btn::Append { c: *c };
    return Some(output);
}

fn parse_times(input: &str) -> Option<Btn> {
    let re = Regex::new(r"\[\*(?<n>\d)\]").unwrap();
    let Some(caps) = re.captures(input) else { return None };
    let n = &caps["n"].parse::<i32>().unwrap();
    let output = Btn::Times { n: *n };
    return Some(output);
}

fn parse_divide(input: &str) -> Option<Btn> {
    let re = Regex::new(r"\[/(?<n>\d)\]").unwrap();
    let Some(caps) = re.captures(input) else { return None };
    let n = &caps["n"].parse::<i32>().unwrap();
    let output = Btn::Divide { n: *n };
    return Some(output);
}

fn parse_replace(input: &str) -> Option<Btn> {
    let replace_re = Regex::new(r"\[(?<from>\d)->(?<to>\d)\]").unwrap();
    let Some(caps) = replace_re.captures(input) else { return None };
    let f = &caps["from"].chars().next().unwrap();
    let t = &caps["to"].chars().next().unwrap();
    let output = Btn::Replace { from: *f, to: *t };
    return Some(output);
}

fn parse_oct(input: &str) -> Option<Btn> {
    let re = Regex::new(r"\[oct\]").unwrap();
    if re.is_match(input) {
        return Some(Btn::Oct);
    }
    return None;
}

fn parse_bksp(input: &str) -> Option<Btn> {
    let re = Regex::new(r"\[bksp\]").unwrap();
    if re.is_match(input) {
        return Some(Btn::Bksp);
    }
    return None;
}
