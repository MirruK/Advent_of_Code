use std::collections::HashSet;

use regex::regex;

#[derive(Debug, Clone, Copy)]
enum Instruction {
    AppendNum(i32),
    Bksp,
    Div(i32),
    Mul(i32),
    Oct,
    Replace(i32, i32),
}

fn parse_instruction(s: &str) -> Instruction {
    let regex_pattern = regex!(
        r"^\[((?<Mul>(\*)(\d+))|(?<Div>(/)(\d+))|(?<Replace>(\d+)(->)(\d+))|(?<Oct>oct)|(?<Bksp>bksp)|(?<AppendNum>\d+))\]$"
    );
    let m = regex_pattern.captures(&s).unwrap();
    if m.name("AppendNum").is_some() {
        Instruction::AppendNum(m.get(14).unwrap().as_str().parse().unwrap())
    } else if m.name("Bksp").is_some() {
        Instruction::Bksp
    } else if m.name("Replace").is_some() {
        let fst = m.get(9);
        let snd = m.get(11);
        Instruction::Replace(
            fst.unwrap().as_str().parse().unwrap(),
            snd.unwrap().as_str().parse().unwrap(),
        )
    } else if m.name("Div").is_some() {
        let v = m.get(7);
        Instruction::Div(v.unwrap().as_str().parse().unwrap())
    } else if m.name("Mul").is_some() {
        let v = m.get(4);
        Instruction::Mul(v.unwrap().as_str().parse().unwrap())
    } else {
        Instruction::Oct
    }
}

fn exec(tape: i32, i: Instruction) -> i32 {
    match i {
        Instruction::AppendNum(n) => (tape.to_string() + &n.to_string())
            .parse()
            .expect("AppendNum on tape did not return valid integer"),
        Instruction::Bksp => {
            let s = tape.to_string();
            let mut it = s.chars();
            it.next_back();
            let f: String = it.collect();
            f.parse::<i32>().unwrap_or(0)
        }
        Instruction::Div(q) => tape / q,
        Instruction::Mul(f) => tape * f,
        Instruction::Oct => format!("{:o}", tape).parse().unwrap(),
        Instruction::Replace(a, b) => tape
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .unwrap(),
    }
}

fn permutations_take_n(xs: &Vec<Instruction>, n: i32) -> Vec<Vec<Instruction>> {
    let mut old_set: Vec<Vec<Instruction>> = xs.iter().map(|v| vec![*v]).collect();
    let mut new_set: Vec<Vec<Instruction>> = vec![];
    for k in 0..n - 1 {
        for m in 0..xs.len() {
            let part: Vec<Vec<Instruction>> = old_set
                .iter()
                .map(|v| {
                    let mut tmp: Vec<Instruction> = v.to_vec();
                    tmp.push(xs[m]);
                    return tmp;
                })
                .collect();
            new_set.extend(part);
        }
        if k == n - 2 {
            return new_set;
        }
        std::mem::swap(&mut new_set, &mut old_set);
        new_set.clear();
    }
    new_set
}

fn main() {
    let instructions_s = include_str!("../input.txt");
    let instructions: Vec<Instruction> = instructions_s
        .split_whitespace()
        .map(|s| parse_instruction(s))
        .collect();
    let permutations = permutations_take_n(&instructions, 3);
    dbg!(&instructions);
    dbg!(&permutations);
    let mut tape = 0;
    let mut uniq: HashSet<i32> = HashSet::new();
    dbg! {tape};
    for perm in permutations {
        for i in perm {
            tape = exec(tape, i);
        }
        // if tape != 0 {
        // dbg! {tape};
        // }
        uniq.insert(tape);
        tape = 0;
    }
    dbg!(uniq.iter().sum::<i32>());
    // dbg!(uniq);
}
