use regex::regex;

#[derive(Debug)]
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

fn combinations_take_three(xs: &Vec<Instruction>) -> Vec<(Instruction, Instruction, Instruction)> {
    vec![(Instruction::Bksp, Instruction::Bksp, Instruction::Bksp)]
    /*
    python draft:

    from typing import Set


    def c(n: int, p: Set[int], acc: list[tuple[int]]):
        if n == 0:
            return []
        if n == 1:
            return tuple(p)
        for e in p:
            print(f"{e = }")
            for el in c(n - 1, p.difference([e]), []):
                if isinstance(el, int):
                    acc += (e, el)
                else:
                    acc.append((e, *el))
        return acc


    print(c(3, set([1, 3, 5, 11, 33]), []))


        */
}

fn main() {
    let instructions_s = include_str!("../test.txt");
    let instructions: Vec<Instruction> = instructions_s
        .split_whitespace()
        .map(|s| parse_instruction(s))
        .collect();
    dbg!(&instructions);
    let mut tape = 0;
    for i in instructions {
        dbg! {tape};
        tape = exec(tape, i);
    }
}
