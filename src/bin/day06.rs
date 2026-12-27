use std::fs;
use std::collections::HashSet;
use std::collections::HashMap;
use std::iter;


fn main() {
    let input_raw = fs::read_to_string("inputs/day06.txt").unwrap();
    let lines_raw = input_raw.lines();

    let lines: Vec<(i32, Vec<i32>)> = lines_raw.map(|l| parse_line(l)).collect();

    let conns_one_way: Vec<(i32, i32)> = lines.iter().flat_map(|(from, tos)| tos.iter().map(|to| (*from, *to))).collect();
    let conns_both_ways: Vec<(i32, i32)> = [conns_one_way.clone(), conns_one_way.iter().map(|(from, to)| (*to, *from)).collect()].concat();

    let nodes = conns_both_ways.iter().map(|(from, _to)| *from).collect::<HashSet<i32>>().into_iter().collect::<Vec<i32>>();

    let conns: Vec<(i32, Vec<i32>)> = nodes
        .iter()
        .map(|c|
                (
                    *c,
                    conns_both_ways.iter().filter_map(|(from, to)| if c == from { Some(*to) } else { None }).collect()
                )
            )
        .collect();

    let neighbors: HashMap<i32, Vec<i32>> = conns.into_iter().collect();

    let mut map: HashMap<(i32, i32), i32> = HashMap::new();

    map.insert((47,30), 1);
    let one_neighbors = neighbors.get(&1).unwrap();
    // Initial guess for these
    map.insert((47,31), one_neighbors[0]);
    map.insert((47,29), one_neighbors[1]);
    map.insert((48,30), one_neighbors[3]);
    map.insert((46,30), one_neighbors[2]);

    let mut open: HashSet<(i32, i32)> = HashSet::new();
    let mut tried: HashSet<(i32, i32)> = HashSet::new();
    let mut closed: HashSet<(i32, i32)> = HashSet::new();
    let mut closed_values: HashSet<i32> = HashSet::new();

    for pos in map.keys() {
        closed.insert(*pos);
        closed_values.insert(*map.get(pos).unwrap());
    }

    for pos in map.keys() {
        for n in neumann(*pos) {
            if !closed.contains(&n) {
                open.insert(n);
            }
        }
    }
    loop {
        let curr = *open.iter().next().unwrap();
        let possibilities_by_neighbor = neumann(curr)
            .iter()
            .filter_map(|np| map.get(np))
            .map(|n| neighbors.get(n).unwrap().clone())
            .collect::<Vec<Vec<i32>>>();
        let possibilities_from_neighbors = possibilities_by_neighbor
            .iter()
            .map(|e| {
                let e_set: HashSet<i32> = e.clone().into_iter().collect();
                e_set
            }).reduce(|acc: HashSet<i32>, e_set| {
                let res: HashSet<i32> = acc.intersection(&e_set).cloned().collect();
                res
            }).unwrap();
        let possibilities: Vec<i32> = possibilities_from_neighbors.iter().cloned().filter(|v| !closed_values.contains(v)).collect();
        //println!("{possibilities_by_neighbor:?}");
        //println!("{possibilities_from_neighbors:?}");
        //println!("{possibilities:?}");
        if possibilities.len() > 1 {
            open.remove(&curr);
            tried.insert(curr);
        } else if let Some(val) = possibilities.first() {
            // Adding a new entry
            open.remove(&curr);
            closed.insert(curr);
            closed_values.insert(*val);
            map.insert(curr, *val);
            for n in neumann(curr) {
                if !closed.contains(&n) {
                    open.insert(n);
                }
            }
        } else {
            // There are no possible value here => edge or an error
            open.remove(&curr);
        }

        //print_map(&map);
        //println!("--------------------------------------------------");

        if open.is_empty() {
            open = tried.clone();
            tried.clear();
        }
        if open.is_empty() {
            break;
        }
    }


    print_map(&map);

    let two_pos = map.iter().find_map(|((x, y), v)| if *v == 2 { Some((*x, *y)) } else { None });
    println!("Two: {two_pos:?}");

    let three_pos = map.iter().find_map(|((x, y), v)| if *v == 3 { Some((*x, *y)) } else { None });
    println!("Three: {three_pos:?}");

    let goal_pos = map.iter().find_map(|((x, y), v)| if *v == 2026 { Some((*x, *y)) } else { None });
    println!("Goal: {goal_pos:?}");
}

fn neumann(pos: (i32, i32)) -> Vec<(i32, i32)> {
    return vec![
        (pos.0+1, pos.1),
        (pos.0-1, pos.1),
        (pos.0, pos.1+1),
        (pos.0, pos.1-1)
    ];
}

fn print_map(map: &HashMap<(i32, i32), i32>) {
    let x_min = *map.keys().map(|(x, _)| x).min().unwrap();
    let x_max = *map.keys().map(|(x, _)| x).max().unwrap();
    let y_min = *map.keys().map(|(_, y)| y).min().unwrap();
    let y_max = *map.keys().map(|(_, y)| y).max().unwrap();

    let width = map.values().map(|v| v.to_string().len()).max().unwrap();


    for y in y_min..=y_max {
        for x in x_min..=x_max {
            let val = map.get(&(x, y));
            let s: String = match val {
                None => iter::repeat_n(' ', width).collect(),
                Some(v) => format!("{:width$}", v.to_string(), width = width)
            };
            print!("|{}", s);
        }

        let width_in_cells: usize = ((x_max-x_min+1) as usize).try_into().unwrap();
        println!();
        println!("{}", iter::repeat_n('-', width_in_cells * (width + 1)).collect::<String>());
    }
}

fn parse_line(line: &str) -> (i32, Vec<i32>) {
    let parts: Vec<&str> = line.split("-").collect();
    let [pre, post] = parts[..] else { todo!() };
    let from = pre.parse::<i32>().unwrap();

    let post_parts = post.split(",");
    let tos: Vec<i32> = post_parts.map(|p| p.parse::<i32>().unwrap()).collect();

    return (from, tos);
}


