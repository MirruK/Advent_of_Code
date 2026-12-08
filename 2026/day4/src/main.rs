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

use std::collections::VecDeque;

fn count(a: &Vec<char>, max_length: u32) -> Vec<&str> {
    assert!(a.len() > 0);
    let mut ret = vec![];
    let reset_char = a[0];
    let last_char = a.last().unwrap();
    let mut acc: VecDeque<char> = VecDeque::with_capacity(a.len().pow(max_length));
    acc.push_front(reset_char);
    let mut nth = 0;
    while (acc.len() <= max_length as usize) {
        while let Some(c) = acc.get(nth) {
            if c == last_char && acc.len() - 1 == nth {
                acc[nth] = reset_char;
            } else {
                break;
            }
        }
        acc[acc.len() - 1] = todo!();
    }
    ret
}

fn main() {
    let alphabet = "helowrd";
}
