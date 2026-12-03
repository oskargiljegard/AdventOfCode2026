use std::fs;


fn main() {
    let input_raw = fs::read_to_string("inputs/day03.txt").unwrap();
    let input_str = input_raw.trim();
    let input: Vec<Vec<char>> = input_str.lines().map(|l| l.chars().collect()).collect();


    let tree_positions_dup: Vec<(usize, usize)> = input.iter().enumerate().map(|(y, row)| row.iter().enumerate().filter(|(_x, c)| **c == '#').map(move |(x, _c)| (x, y))).flatten().collect();
    let mut tree_positions = vec![];
    for (x, y) in tree_positions_dup {
        if tree_positions.contains(&(x, y)) {
            continue;
        }
        if tree_positions.contains(&(y, x)) {
            continue;
        }
        tree_positions.push((x, y));
    }


    //let tree_pairs: Vec<((usize, usize), (usize, usize))> =  tree_positions.clone().iter().map(|a| tree_positions.clone().iter().map(|b| (*a, *b)).collect::<Vec<((usize, usize),(usize, usize))>>()).flatten().filter(|((x1, y1), (x2, y2))| x1*10000+y1 < x2*10000+y2).collect();
    let tree_pairs_usize: Vec<((usize, usize), (usize, usize))> =  tree_positions.clone().iter().map(|a| tree_positions.clone().iter().map(|b| (*a, *b)).collect::<Vec<((usize, usize),(usize, usize))>>()).flatten().filter(|((x1, y1), (x2, y2))| x1*10000+y1 < x2*10000+y2).collect();

    let tree_pairs: Vec<_> = tree_pairs_usize.iter().map(|((x1, y1), (x2, y2))| ((*x1 as i32, *y1 as i32), (*x2 as i32, *y2 as i32))).collect();


    let mut count = 0;
    for ((x1, y1), (x2, y2)) in tree_pairs.clone() {
        let dx = x2 - x1;
        let dy = y2 - y1;

        let sib1 = ((x1 - dy),(y1 + dx) , (x2 - dy),(y2 + dx));
        let sib2 = ((x1 + dy),(y1 - dx) , (x2 + dy),(y2 - dx));
        // need to get a set to dedup all 4 corners
    }



    ///// part 1
    /*
    
    let pairs_per_row: Vec<Vec<(usize, usize)>> = input.iter().map(|row| {
        let tree_indexes: Vec<usize> = row.iter().enumerate().filter(|(_i, c)| **c == '#').map(|(i, _c)| i).collect();
        let tree_pairs: Vec<(usize, usize)> =  tree_indexes.clone().iter().map(|a| tree_indexes.clone().iter().map(|b| (*a, *b)).collect::<Vec<(usize, usize)>>()).flatten().filter(|(a, b)| a < b).collect();
        tree_pairs
    }).collect();
    println!("{:?}", pairs_per_row);

    let mut count = 0;

    for start_y in 0..pairs_per_row.len() {
        for pair in pairs_per_row[start_y].clone() {
            let dist = pair.1 - pair.0;
            let sibling_y = start_y + dist;
            if sibling_y >= pairs_per_row.len() { continue; }
            let sibling = pairs_per_row[start_y + dist].clone();
            if sibling.contains(&pair) {
                println!("{pair:?}");
                count+=1;
            }
        }
    }

    println!("{count}")
    */



    /*
    let r1 = input[0].clone();
    let tree_indexes: Vec<usize> = r1.iter().enumerate().filter(|(_i, c)| **c == '#').map(|(i, _c)| i).collect();
    let tree_pairs: Vec<(usize, usize)> =  tree_indexes.clone().iter().map(|a| tree_indexes.clone().iter().map(|b| (*a, *b)).collect::<Vec<(usize, usize)>>()).flatten().filter(|(a, b)| a < b).collect();
    println!("{:?}", tree_pairs);
    */

    /*
    for y in 0..input.len() {
        println!("row {}", y);
        let row = input[y].clone();
        for x in 0..row.len() {
            let e = row[x];
            println!("{}", e);
        }
    }
    */
}
