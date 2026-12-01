// Template file from https://github.com/nikeedev/aoc

use std::{env, fs, process};


fn part1and2(input: String) {
    let splitted: Vec<&str> = input.split("\r\n").collect();
    
    let mut ids: Vec<(&str, i32)> = vec![];
    
    for word in splitted {
        let mut found = false;
        for id in ids.iter_mut() {
            if word == id.0 {
                id.1 += 1;
                found = true;
                break;
            }
        }
        if !found && !word.is_empty() { ids.push((word, 1)); }
    }
 
    // Part 1
    ids.sort_by_key(|a| std::cmp::Reverse(a.1));

    let first: i32 = ids[0].0.parse().unwrap();
    let second: i32 = ids[1].0.parse().unwrap();
    let third: i32 = ids[2].0.parse().unwrap();
    
    let product = first * second * third;

    println!("Product of top 3 most used IDs: {} * {} * {} = {}", first, second, third, product);

    // Part 2
    ids.sort_by_key(|a| a.1);

    let first: i32 = ids[0].0.parse().unwrap();
    let second: i32 = ids[1].0.parse().unwrap();
    let third: i32 = ids[2].0.parse().unwrap();
    
    let product = first * second * third;

    println!("Product of top 3 least used IDs: {} * {} * {} = {}", first, second, third, product);

}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    let file: String = if args.len() >= 2 {
        match fs::read_to_string(args[1].clone()) {
            Ok(x) => x,
            Err(x) => panic!("Error reading file: {}", x)
        }
    } else {
        println!("Usage: <input file>");
		process::exit(1);
    };

    part1and2(file);
    // or part1 and part2 separetly if nessecary
}
