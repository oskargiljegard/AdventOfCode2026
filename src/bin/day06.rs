use std::fs;
use std::collections::HashSet;
use std::collections::HashMap;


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



    let corner = neighbors.iter().find(|(_f, tos)| tos.len() == 2).unwrap().0;
    println!("{corner:?}");

    let mut line = Vec::new();
    line.push(corner);

    let mut current = corner;
    let mut adj: Vec<i32> = neighbors.get(corner).unwrap().to_vec();

    for _i in 1..99 {
        let Some(next) = neighbors.get(&adj[0]).unwrap().into_iter().filter(|n| neighbors.get(&adj[1]).unwrap().contains(n) && *n != current).next() else {
            println!("No next");
            break;
        };
        current = next;
        line.push(current);
        let new_adj = neighbors.get(&current).unwrap().iter().filter(|n| !adj.contains(n)).cloned().collect::<Vec<_>>();
        adj = new_adj;
        if adj.len() != 2 {
            let len = adj.len();
            println!("Wrong adj: {len}");
            break;
        }
    }

    println!("{line:?}");
    let other_corner_neighbors = neighbors.get(&line.last().unwrap());
    println!("{other_corner_neighbors:?}");

    let len = line.len();
    println!("{len}");
    let mid = line[len/2];
    println!("{mid}");





}

fn parse_line(line: &str) -> (i32, Vec<i32>) {
    let parts: Vec<&str> = line.split("-").collect();
    let [pre, post] = parts[..] else { todo!() };
    let from = pre.parse::<i32>().unwrap();

    let post_parts = post.split(",");
    let tos: Vec<i32> = post_parts.map(|p| p.parse::<i32>().unwrap()).collect();

    return (from, tos);
}


