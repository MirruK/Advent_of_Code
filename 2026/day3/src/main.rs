fn add_tuple(first: (usize, usize), other: (usize, usize)) -> (usize, usize) {
    (first.0 + other.0, first.1 + other.1)
}

fn find_corners(
    map: &Vec<Vec<char>>,
    pos: (usize, usize),
    coord_init: (usize, usize),
    rotation_init: usize,
) -> Option<(
    (usize, usize),
    (usize, usize),
    (usize, usize),
    (usize, usize),
    (usize, usize),
    usize,
)> {
    // dbg!(pos, coord_init, rotation_init);
    let mut rotation: usize = rotation_init;
    let mut coords = coord_init;
    // For entire diagonal starting at pos
    while coords.0 < map.len() && coords.1 < map[0].len() {
        // For all possible rotations
        while rotation < coords.0 - pos.0 {
            if map[pos.0][pos.1 + rotation] == '#'
                && map[pos.0 + rotation][coords.1] == '#'
                && map[coords.0][coords.1 - rotation] == '#'
                && map[coords.0 - rotation][pos.1] == '#'
            {
                let bot_right = (coords.0, coords.1 - rotation);
                let top_right = (pos.0 + rotation, coords.1);
                let bot_left = (coords.0 - rotation, pos.1);
                return Some((
                    (pos.0, pos.1 + rotation),
                    top_right,
                    bot_right,
                    bot_left,
                    coords,
                    rotation + 1,
                ));
            }
            rotation = rotation + 1;
        }
        rotation = 0;
        coords = add_tuple(coords, (1, 1));
    }
    None
}

fn main() {
    let input = include_str!("../input.txt");
    let map: Vec<Vec<char>> = input
        .lines()
        .map(|v| v.chars().collect::<Vec<char>>())
        .collect();
    let mut count = 0;
    let mut init;
    let mut rot_init = 0;
    for i in 0..map.len() - 1 {
        for j in 0..map[i].len() - 1 {
            init = (i, j);
            while let Some(curr) = find_corners(&map, (i, j), init, rot_init) {
                // dbg!(&curr);
                count += 1;
                init = curr.4;
                rot_init = curr.5;
                if rot_init >= init.0 - i {
                    init = (init.0 + 1, init.1 + 1);
                    rot_init = 0;
                }
            }
        }
    }
    dbg!(count);
}
