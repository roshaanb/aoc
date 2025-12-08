use std::fs::read_to_string;
use std::time::Instant;

fn main() {
    let start = Instant::now();

    let rotations: Vec<i32> = read_to_string("input.txt")
        .unwrap()
        .lines()
        .map(|x| x.replace("L", "-"))
        .map(|x| x.replace("R", ""))
        .map(|x| x.parse::<i32>().unwrap())
        .collect();

    // part 1
    let result1: i32 = part1(rotations.clone());
    println!("Part 1: {}", result1);

    // part 2
    let result2: i32 = part2(rotations);
    println!("Part 2: {}\n        {:?}", result2, start.elapsed());
}

fn part1(rotations: Vec<i32>) -> i32 {
    let mut location: i32 = 50;
    let mut password: i32 = 0;

    for rotation in rotations.iter() {
        location += rotation;
        if location.rem_euclid(100) == 0 {
            password += 1;
        }
    }

    return password;
}

fn part2(rotations: Vec<i32>) -> i32 {
    let mut current_location: i32 = 50;
    let mut password: i32 = 0;

    for mut rotation in rotations.into_iter() {
        if rotation > 100 {
            password += (rotation - rotation.rem_euclid(100)) / 100;
            rotation = rotation.rem_euclid(100);
        }

        if rotation < -99 {
            let absolute_rotation = -rotation;
            let absolute_rotation_hundreds_val =
                absolute_rotation - absolute_rotation.rem_euclid(100);
            password += absolute_rotation_hundreds_val / 100;
            rotation += absolute_rotation_hundreds_val;
        }

        if (current_location + rotation).rem_euclid(100) == 0 {
            password += 1;
        }

        if current_location != 0
            && (current_location + rotation > 100 || current_location + rotation < 0)
        {
            password += 1;
        }

        current_location = (current_location + rotation).rem_euclid(100);
    }

    return password;
}
