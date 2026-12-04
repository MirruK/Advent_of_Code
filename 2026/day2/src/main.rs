use std::collections::HashMap;

fn color_to_pos(c: char) -> i32 {
    match c {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("WTF color_to_pos {c}"),
    }
}

fn pos_to_color(i: i32) -> char {
    match i {
        1 => 'r',
        2 => 'o',
        3 => 'y',
        4 => 'g',
        5 => 'b',
        6 => 'v',
        _ => panic!("WTF pos_to_color {i}"),
    }
}

fn mov(a: (i32, char)) -> (i32, char) {
    let curr_pos = a.0;
    let desired_pos = color_to_pos(a.1);
    let step;
    if curr_pos == desired_pos {
        step = 6;
    } else if curr_pos < desired_pos {
        step = desired_pos - curr_pos;
    } else {
        step = desired_pos + (6 - curr_pos);
    }
    (step, a.1)
}

fn pool_from(input: &str) -> HashMap<char, i32> {
    let mut m: HashMap<char, i32> = HashMap::new();
    input.chars().for_each(|v| {
        m.insert(v, m.get(&v).unwrap_or(&0) + 1);
    });
    m
}

fn cycle(n: i32) -> i32 {
    match n % 6 {
        0 => 6,
        _ => n % 6,
    }
}

fn get_furthest(pool: &HashMap<char, i32>, curr: i32) -> (i32, char) {
    let mut a = cycle(curr);
    let mut repeat = false;
    let mut vo = pool.get(&pos_to_color(a));
    while vo.is_none_or(|x| x == &0) {
        if repeat && (a == curr) {
            // Indicate end of instruction stream
            return (-1, 'r');
        }
        repeat = true;
        a = cycle(a - 1);
        dbg!(a);
        vo = pool.get(&pos_to_color(a));
        dbg!(vo);
    }
    let color = pos_to_color(a);
    (a, color)
}

fn calculate_distance(instructions: &str, start: (i32, char)) -> i32 {
    let mut dist = 0;

    instructions.chars().fold(start, |acc, curr| {
        let d = mov((acc.0, curr));
        dist += d.0;
        return (color_to_pos(d.1), d.1);
    });
    dist
}

fn main() {
    let instructions = include_str!("../input.txt").strip_suffix("\n").unwrap();
    let mut m = pool_from(instructions);
    let curr = 1;
    let dist_part1 = calculate_distance(instructions, (1, 'r'));
    // Build the optimal sequence of jumps
    let mut seq = String::with_capacity(instructions.len());
    while let (curr, remove) = get_furthest(&m, curr)
        && curr != -1
    {
        seq.push(remove);
        // Decrement
        m.insert(remove, m.get(&remove).unwrap_or(&1) - 1);
    }
    dbg!(&seq);
    let dist_part2 = calculate_distance(&seq, (1, 'r'));
    dbg!(dist_part1);
    dbg!(dist_part2);
}
