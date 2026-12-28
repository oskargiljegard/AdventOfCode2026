use std::fs;
use std::collections::HashMap;
use regex::Regex;

#[derive(Debug)]
struct LocationInstruction {
    loc: String,
    instr: Instruction,
}

#[derive(Debug)]
enum Instruction {
    Known { x: i32, y: i32 },
    Relative { from: String, dx: i32, dy: i32 },
    Between { loc1: String, loc2: String },
}

fn main() {
    let input_raw = fs::read_to_string("inputs/day07.txt").unwrap();
    let lines_raw = input_raw.lines();
    let loc_instrs = lines_raw.map(|l| parse(l).unwrap());
    let loc_to_instr: HashMap<String, Instruction> = loc_instrs.map(|li| (li.loc, li.instr)).collect();

    let shovel = &loc_to_instr["SHOVEL"];
    println!("{shovel:?}");
    let shovel_pos = get_pos("SHOVEL", &loc_to_instr);
    println!("{shovel_pos:?}");

    let x_pos = get_pos("X", &loc_to_instr);
    println!("{x_pos:?}");
}

fn get_pos(loc: &str, loc_to_instr: &HashMap<String, Instruction>) -> (i32, i32) {
    match loc_to_instr.get(loc) {
        None => panic!("no value found"),
        Some(Instruction::Known { x, y }) => return (*x, *y),
        Some(Instruction::Relative { from, dx, dy }) => {
            let (fx, fy) = get_pos(from, loc_to_instr);
            return (fx+dx, fy+dy);
        },
        Some(Instruction::Between { loc1, loc2 }) => {
            let (x1, y1) = get_pos(loc1, loc_to_instr);
            let (x2, y2) = get_pos(loc2, loc_to_instr);
            let mx = x1 + (x2 - x1)/2;
            let my = y1 + (y2 - y1)/2;
            return (mx, my);
        }
    }
}

fn parse(input: &str) -> Option<LocationInstruction> {
    if let Some(li) = parse_known(input) { return Some(li) };
    if let Some(li) = parse_relative(input) { return Some(li) };
    if let Some(li) = parse_between(input) { return Some(li) };
    return None;
}

fn parse_known(input: &str) -> Option<LocationInstruction> {
    let re = Regex::new(r"(?<loc>\w+) is at (?<x>\d+),(?<y>\d+)").unwrap();
    let Some(caps) = re.captures(input) else { return None };
    let loc = (&caps["loc"]).to_owned();
    let x = caps["x"].parse::<i32>().unwrap();
    let y = caps["y"].parse::<i32>().unwrap();
    let output = Some(LocationInstruction { loc, instr: Instruction::Known { x, y } });
    return output;
}

fn parse_relative(input: &str) -> Option<LocationInstruction> {
    let re = Regex::new(r"(?<loc>\w+) is (?<dx>[+-]\d+),(?<dy>[+-]\d+) from (?<from>\w+)").unwrap();
    let Some(caps) = re.captures(input) else { return None };
    let loc = (&caps["loc"]).to_owned();
    let dx = caps["dx"].parse::<i32>().unwrap();
    let dy = caps["dy"].parse::<i32>().unwrap();
    let from = (&caps["from"]).to_owned();
    let output = Some(LocationInstruction { loc, instr: Instruction::Relative { from, dx, dy } });
    return output;
}

fn parse_between(input: &str) -> Option<LocationInstruction> {
    let re = Regex::new(r"(?<loc>\w+) is between (?<loc1>\w+) and (?<loc2>\w+)").unwrap();
    let Some(caps) = re.captures(input) else { return None };
    let loc = (&caps["loc"]).to_owned();
    let loc1 = (&caps["loc1"]).to_owned();
    let loc2 = (&caps["loc2"]).to_owned();
    let output = Some(LocationInstruction { loc, instr: Instruction::Between { loc1, loc2 } });
    return output;
}
