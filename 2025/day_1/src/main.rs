use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;

fn read_lines(file: &str) -> Vec<i32> {
    let input_file = File::open(file).expect("Should be able to open file");
    let buffered = BufReader::new(input_file);
    let mut data: Vec<i32> = Vec::new();

    for line in buffered.lines() {
        let line = line.expect("Should be able to read line");
        if &line[..1] == "L" {
            data.push((&line[1..]).parse::<i32>().unwrap() * -1);
        } else {
            data.push((&line[1..]).parse::<i32>().unwrap());
        }
    }

    data
}

fn main() {
    let start = Instant::now();
    let file = "input.txt";

    let rotations: Vec<i32> = read_lines(file);

    // part 1
    {
        let start = Instant::now();
        let result1: i32 = part1(&rotations);
        println!("Part 1: {} in {:?}", result1, start.elapsed());
    }

    // part 2
    {
        let start = Instant::now();
        let result2: i32 = part2(&rotations);
        println!("Part 1: {} in {:?}", result2, start.elapsed());
    }

    println!("Day 1 runs in {:?}", start.elapsed())
}

fn part1(rotations: &Vec<i32>) -> i32 {
    let mut location: i32 = 50;
    let mut password: i32 = 0;

    rotations.iter().for_each(|&rotation| {
        location += rotation;
        if location.rem_euclid(100) == 0 {
            password += 1;
        }
    });

    password
}

fn part2(rotations: &Vec<i32>) -> i32 {
    let mut current_location: i32 = 50;
    let mut password: i32 = 0;

    rotations.into_iter().for_each(|&rotation| {
        let hundreds_value: i32 = rotation.abs() - (rotation.abs()).rem_euclid(100);
        password += hundreds_value / 100;

        let equivalent_position = current_location + rotation - rotation.signum() * hundreds_value;

        if (equivalent_position).rem_euclid(100) == 0 {
            password += 1;
        }

        if current_location != 0 && (equivalent_position > 100 || equivalent_position < 0) {
            password += 1
        }

        current_location = (current_location + rotation).rem_euclid(100);
    });

    password
}
