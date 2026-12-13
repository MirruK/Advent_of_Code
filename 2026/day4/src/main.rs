/*
    ?rv => vr
    o??v???y =>
    ??bg?v?? => bvbg
    rvrvrv => rv/vr
    ??b????? => b

    for s: String in input.lines()
    1. alphabet = {uniq(chars(s))}

    mask_generator(alphabet = {r, v}) {
        yield iterator with (r), (v), (rr), (rv), (vv)
        essentially: counting base_alphabet.size()
        in this case base-2, r => 0, v => 1, vr => 10, rv

        alphabet = {b,g,v}
        base-3: b, g, v, [bb], bg, bv, [gb], [gg], gv, [vb], [vg], [vv], [bbb], bbg, bbv, bgb, bgg, bgv, bvb, bvg, bvv, [gbb], gbg, gbv, [ggb], [ggg], ggv, gvb, gvg, gvv, [vbb], vbg, vbv, vgb, v

    }


*/

use std::{
    collections::HashSet,
    fs::File,
    io::Write,
    time::{SystemTime, UNIX_EPOCH},
};

fn count(n: usize, alphabet: &str) -> Vec<String> {
    let max_num = (alphabet.len() - 1).to_string();
    let mut s: Vec<String> = "0".repeat(n).chars().map(|c| c.to_string()).collect();
    let f: Vec<String> = vec![max_num.clone(); n];
    let mut strs: Vec<String> = vec![];
    let mut nth = s.len() - 1;
    loop {
        strs.push(s.join(""));
        if s == f {
            return strs;
        }
        if s[nth] == max_num {
            s[nth] = "0".to_string();
            if nth > 0 {
                nth -= 1;
            } else {
                nth = s.len() - 1;
            }
        } else {
            s[nth] = (s[nth].parse::<usize>().unwrap() + 1).to_string();
            nth = s.len() - 1;
        }
    }
}

fn s_contains_pattern(pat: &str, s: &str) -> bool {
    let bs = s.as_bytes();
    // for offset in 0..pat.len() {
    let pat_str = pat.to_string();
    let mut repeated_pat = pat_str.clone(); // = pat_str[offset..].to_string() + &pat_str;
    while repeated_pat.len() <= s.len() {
        repeated_pat = repeated_pat + &pat_str;
    }
    // dbg!(&repeated_pat);
    for (idx, c) in repeated_pat.char_indices() {
        if idx >= s.len() {
            // println!("Matching pattern and string");
            // dbg!(pat);
            // dbg!(s);
            return true;
        }
        if bs[idx] != (c as u8) && bs[idx] != ('?' as u8) {
            return false;
        }
        // }
    }
    true
}

fn divmod(p: u64, q: u64) -> (u64, u64) {
    (p / q, p % q)
}

fn main() {
    let input = include_str!("../input.txt");
    let tod = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let secs_from_midnight = tod % 86400;
    let (hh_notz, rem) = divmod(secs_from_midnight, 3600);
    let hh = hh_notz + 2;
    let (mm, ss) = divmod(rem, 60);
    let of = format!("out-{hh}:{mm}:{ss}.out",);
    let mut outfile = File::create(of).unwrap();

    let mut tot = 0;
    for line in input.lines() {
        let mut h: HashSet<char> = line.chars().collect();
        h.remove(&'?');
        if h.is_empty() || h.len() == 1 {
            tot += 1;
            continue;
        }
        let alphabet: String = h.iter().collect();
        'inner: for n in 1..line.len() + 1 {
            let strs = count(n, &alphabet);
            // dbg!(&n);
            // dbg!(&alphabet);
            // dbg!(&strs.len());
            let patterns: Vec<String> = strs
                .iter()
                .map(|v| {
                    v.chars()
                        .map(|c| {
                            let idx: u32 = c.to_digit(10).unwrap();
                            return alphabet.as_bytes()[idx as usize] as char;
                        })
                        .collect()
                })
                .collect();
            for pat in patterns {
                if s_contains_pattern(&pat, line) {
                    let _ = outfile.write(format!("input: {}\t", &line).as_bytes());
                    let _ = outfile
                        .write(format!("pattern: {pat}\t length: {}\n", pat.len()).as_bytes());
                    tot += pat.len();
                    break 'inner;
                }
            }
            let _ = outfile.write(format!("input: {}\t NO PATTERN MATCHED \n", &line).as_bytes());
        }
        // break;
    }
    dbg!(tot);
}
