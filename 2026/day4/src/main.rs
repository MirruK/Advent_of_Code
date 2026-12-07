/*
    ?rv => vr
    o??v???y =>
    ??bg?v?? => bvbg
    rvrvrv => rv/vr
    ??b????? => b

    for s: String in input.lines()
    1. alphabet = {uniq(chars(s))}
    2. pattern = shortest_repeating_substring(s)


    Start -> CharNode('r') -> CharNode('r') -> CharNode('v') -> None
          \
           -> CharNode('v') -> CharNode('r') -> CharNode('v') -> None
                            | -> 'v' -> 'b' -> 'g' ->
                            |
                            |  -> 'b'
                            | /
           -> CharNode('v') | -> CharNode('g') -> CharNode('v') -> None
          /
    Start -> CharNode('b') -> CharNode('r') -> CharNode('v') -> None
          \
           -> CharNode('g') -> CharNode('r') -> CharNode('v') -> None

           -> CharNode('v') -> CharNode('r') -> CharNode('v') -> None

*/

use std::cell::RefCell;
use std::rc::Rc;

#[derive(PartialEq, Clone, Debug)]
struct CharNode {
    c: Option<char>,
    children: RefCell<Vec<Rc<CharNode>>>,
    parent: Option<Rc<CharNode>>,
}

fn shortest_repeating_substring(s: &str) -> Rc<CharNode> {
    let mut prev = Rc::new(CharNode {
        c: None,
        children: RefCell::new(vec![]),
        parent: None,
    });
    let root = Rc::clone(&prev);
    for c in s.chars() {
        let next = Rc::new(CharNode {
            c: Some(c),
            children: RefCell::new(vec![]),
            parent: Some(Rc::clone(&prev)),
        });
        prev.children.borrow_mut().push(Rc::clone(&next));
        prev = next;
    }
    return root;
}

fn print_tree(root: &Rc<CharNode>) {
    let c = root.c;
    let n = &root.children;
    for child in n.borrow().iter() {
        print_tree(child)
    }
    match c {
        None => (),
        Some(c) => println!("{c}"),
    }
}

fn main() {
    println!("Hello, world!");
    let root = shortest_repeating_substring("hello world");
    print_tree(&root);
}
