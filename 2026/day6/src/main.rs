use std::collections::HashMap;

fn parse_edges(node_edge_map: &mut HashMap<i32, Vec<i32>>, s: &str) {
    let mut sp = s.split("-");
    let fst = sp.next().expect("Expected row to have - delimiter");
    let rest = sp.next().expect("Expected edges after - sign in input row");
    let node: i32 = fst.parse().unwrap();
    let rest_nums: Vec<i32> = rest.split(",").map(|v| v.parse().unwrap()).collect();
    let edge_info = node_edge_map.get(&node);
    match edge_info {
        Some(es) => {
            node_edge_map.insert(node, [es.clone(), rest_nums.clone()].concat());
        }
        None => {
            node_edge_map.insert(node, rest_nums.clone());
        }
    }
    rest_nums.clone().iter().for_each(|v| {
        let edges_other = node_edge_map.get(v);
        if edges_other.is_some() {
            let mut es = edges_other.unwrap().clone();
            es.push(node);
            node_edge_map.insert(*v, es);
        } else {
            node_edge_map.insert(*v, vec![node]);
        }
    });
    ()
}

fn find_peripheral_nodes(node_edge_map: &mut HashMap<i32, Vec<i32>>) {
    // The periphery holds all the nodes that have been traversed from the outside of the grid inwards
    // When only one node is left in the periphery vec, we have found the central node
    let mut periphery: Vec<i32> = vec![];
    while node_edge_map.len() > 1 {
        periphery.clear();
        // Find outside-most nodes
        for (node, edges) in node_edge_map.iter_mut() {
            if edges.len() < 4 {
                periphery.push(*node);
            }
        }
        // Remove edges to outside-most nodes from all nodes
        for n in &periphery {
            for edges in node_edge_map.values_mut() {
                edges.extract_if(.., |x| x == n).for_each(drop);
            }
        }
        // Remove the outside-most nodes from the graph
        for n in &periphery {
            node_edge_map.remove(n);
        }
    }
}

fn main() {
    let raw_edges = include_str!("../input.txt");
    let mut node_edge_map: HashMap<i32, Vec<i32>> = HashMap::new();
    for s in raw_edges.lines() {
        parse_edges(&mut node_edge_map, s);
    }
    find_peripheral_nodes(&mut node_edge_map);
    dbg!(node_edge_map);
}
