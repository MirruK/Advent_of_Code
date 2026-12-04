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

fn get_furthest(pool: &mut HashMap<i32, i32>, curr: i32) -> i32 {
    let mut a = curr;
    while !pool.get(&a).is_some() {
        a = curr + 1;
    }
    pool.insert(a, pool.get(&a).unwrap_or(&0) - 1);
    a
}

fn main() {
    let instructions = include_str!("../input.txt").strip_suffix("\n").unwrap();
    let mut dist = 0;

    instructions.chars().fold((1, 'r'), |acc, curr| {
        let d = mov((acc.0, curr));
        dist += d.0;
        return (color_to_pos(d.1), d.1);
    });
    let mut m = pool_from(instructions);
    while get_furthest(m, curr) != 1 {}
    dbg!(dist);
}
