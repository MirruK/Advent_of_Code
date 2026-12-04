use std::collections::HashMap;

fn main() {
    let mut m: HashMap<i32, i32> = HashMap::new();
    let input = include_str!("../input.txt");
    input.lines().for_each(|v| {
        let a = v.parse::<i32>().unwrap();
        m.insert(a, m.get(&a).unwrap_or(&0) + 1);
    });
    let mut v: Vec<(i32, i32)> = m.iter().map(|a| (*a.0, *a.1)).collect();

    v.sort_by(|a, b| return b.1.cmp(&a.1));
    dbg!(&v);
    let ans = v[0].0 * v[1].0 * v[2].0;
    dbg!(ans);
    v.sort_by(|a, b| return a.1.cmp(&b.1));
    let ans2 = v[0].0 * v[1].0 * v[2].0;
    dbg!(ans2);
}
