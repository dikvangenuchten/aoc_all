use std::{
    cmp::Reverse, collections::{BinaryHeap, HashMap, HashSet, VecDeque}, str::FromStr,
};

pub fn solve_day(input_file: &str) -> (u32, (i32, i32)) {
    let parsed = parse(input_file);
    let a = part_a(&parsed);
    let b = part_b(&parsed);
    (a, b)
}

#[derive(Debug, PartialEq)]
struct Light {
    id: u32,
    connected: Vec<u32>,
}

#[derive(Debug)]
struct ParseError;

impl FromStr for Light {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((id, connections)) = s.split_once('-') {
            let id: u32 = id.parse::<u32>().unwrap();
            let connected = connections
                .split(',')
                .map(|c| c.parse::<u32>().unwrap())
                .collect();
            return Ok(Light { id, connected });
        }

        todo!()
    }
}

impl Light {
    fn new(id: u32, connected: Vec<u32>) -> Light {
        Light { id, connected }
    }
}

#[derive(Debug, PartialEq, PartialOrd, Eq, Ord)]
struct Node {
    id: u32,
    coord: (i32, i32),
}

impl Node {
    fn new(id: u32, coord: (i32, i32)) -> Node {
        Node { id, coord }
    }
}

fn create_connection_map(lights: &[Light]) -> HashMap<u32, HashSet<u32>> {
    let mut connection_map: HashMap<u32, HashSet<u32>> = HashMap::with_capacity(lights.len());

    for light in lights {
        connection_map
            .entry(light.id)
            .or_default()
            .extend(light.connected.iter());
        for other in light.connected.iter() {
            connection_map.entry(*other).or_default().insert(light.id);
        }
    }
    connection_map
}

fn part_a(input: &[Light]) -> u32 {
    let mut connection_map = create_connection_map(input);

    while connection_map.len() > 1 {
        let mut side_lights = vec![];
        for (id, connected_to) in connection_map
            .iter()
            .filter(|(_, connections)| connections.len() < 4)
        {
            side_lights.push((*id, connected_to.clone()));
        }
        for (id, connected_to) in side_lights {
            connection_map.remove(&id);
            for other in connected_to {
                connection_map.entry(other).and_modify(|e| {
                    e.remove(&id);
                });
            }
        }
    }
    connection_map.drain().next().unwrap().0
}

fn part_b(input: &[Light]) -> (i32, i32) {
    let connection_map = create_connection_map(input);
    let mut nodes = vec![
        Node::new(1, (47, 30)),
        Node::new(2, (29, 59)),
        Node::new(3, (56, 35)),
    ];

    let mut remaining_nodes: VecDeque<u32> = input
        .iter()
        .map(|l| l.id)
        .filter(|id| !vec![1, 2, 3].contains(id))
        .collect();

    let target_node = 2026;
    find_point(
        &connection_map,
        nodes[0].coord,
        nodes[1].coord,
        nodes[2].coord,
        &target_node,
    );
    let mut target_coord = find_unique_point(&connection_map, &nodes, &target_node);
    while target_coord.is_none() && let Some(node) = remaining_nodes.pop_front() {
        if let Some(coord) = find_unique_point(&connection_map, &nodes, &node) {
            nodes.push(Node::new(node, coord));
            target_coord = find_unique_point(&connection_map, &nodes, &target_node);
        } else {
            remaining_nodes.push_back(node);
        }
    }
    target_coord.unwrap()
}

fn find_point(
    connection_map: &HashMap<u32, HashSet<u32>>,
    coord_1: (i32, i32),
    coord_2: (i32, i32),
    coord_3: (i32, i32),
    target_node: &u32,
) -> Option<(i32, i32)> {
    let distance_coord_1 = node_distance(&connection_map, &1, target_node) as i32;
    let distance_coord_2 = node_distance(&connection_map, &2, target_node) as i32;
    let distance_coord_3 = node_distance(&connection_map, &3, target_node) as i32;

    let mut possibled_coords = vec![];

    for x_offset in (-distance_coord_1)..=distance_coord_1 {
        let remaining = distance_coord_1 - x_offset.abs();
        for y_offset in [-remaining, remaining] {
            let possible_coord = (coord_1.0 + x_offset, coord_1.1 + y_offset);
            assert_eq!(distance_coord_1, coord_distance(coord_1, possible_coord));
            if coord_distance(coord_2, possible_coord) == distance_coord_2
                && coord_distance(coord_3, possible_coord) == distance_coord_3
            {
                possibled_coords.push(possible_coord);
            }
        }
    }
    if possibled_coords.len() == 0 {
        panic!("No valid location found!")
    } else if possibled_coords.len() == 1 {
        return Some(possibled_coords[0]);
    } else {
        None
    }
}

fn find_unique_point(
    connection_map: &HashMap<u32, HashSet<u32>>,
    nodes: &[Node],
    target_node: &u32,
) -> Option<(i32, i32)> {
    let mut distance_nodes: BinaryHeap<(Reverse<i32>, &Node)> = nodes
        .iter()
        .map(|node| {
            (
                Reverse(node_distance(connection_map, &node.id, target_node) as i32),
                node,
            )
        })
        .collect();

    let (rev_distance, Node { id, coord }) = distance_nodes.pop()?;
    let distance = rev_distance.0;
    let remaining_nodes = distance_nodes.drain().collect::<Vec<_>>();

    let mut possible_coord = None;
    for x_offset in (-distance)..=distance {
        let remaining = distance - x_offset.abs();
        for y_offset in [-remaining, remaining] {
            let check_coord = (coord.0 + x_offset, coord.1 + y_offset);
            assert_eq!(distance, coord_distance(*coord, check_coord));
            if remaining_nodes
                .iter()
                .all(|(distance, n)| coord_distance(n.coord, check_coord) == distance.0)
            {
                if possible_coord.is_some() {
                    return None;
                } else {
                    possible_coord = Some(check_coord);
                }
            }
        }
    }

    if possible_coord.is_none() {
        println!("Warning no valid location for node: {target_node}");
    }
    return possible_coord;
}

fn coord_distance(coord_1: (i32, i32), coord_2: (i32, i32)) -> i32 {
    let x = (coord_1.0 - coord_2.0).abs();
    let y = (coord_1.1 - coord_2.1).abs();
    x + y
}

fn node_distance(
    connection_map: &HashMap<u32, HashSet<u32>>,
    start_node: &u32,
    target_node: &u32,
) -> u32 {
    let mut queue = BinaryHeap::with_capacity(connection_map.len());
    let mut distance_map = HashMap::with_capacity(connection_map.len());
    let mut visited = HashSet::with_capacity(connection_map.len());

    distance_map.insert(start_node, 0);
    queue.push((Reverse(0), start_node));

    while let Some((distance, node)) = queue.pop() {
        let connected_nodes = connection_map.get(&node).unwrap();
        let cur_distance = distance.0 + 1;

        for new_node in connected_nodes {
            if new_node == target_node {
                return cur_distance;
            }
            if visited.insert(new_node) {
                queue.push((Reverse(cur_distance), new_node));
            }
        }
    }
    u32::MAX
}

fn parse(input: &str) -> Vec<Light> {
    input
        .lines()
        .map(Light::from_str)
        .collect::<Result<Vec<Light>, ParseError>>()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::days::read_test_day_input;
    use rstest::{fixture, rstest};

    #[fixture]
    fn test_input() -> String {
        "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n".to_string()
    }

    #[rstest]
    fn test_parse(test_input: String) {
        let expected = vec![
            Light::new(7, vec![8]),
            Light::new(6, vec![9, 8]),
            Light::new(1, vec![4, 6]),
            Light::new(5, vec![7, 6, 2]),
            Light::new(9, vec![2, 4]),
            Light::new(3, vec![1]),
            Light::new(8, vec![3]),
        ];

        assert_eq!(parse(&test_input), expected);
    }

    #[rstest]
    fn test_part_a(test_input: String) {
        let parsed = parse(&test_input);
        assert_eq!(part_a(&parsed), 6);
    }

    #[rstest]
    #[case(4, 7, 4)]
    #[case(7, 4, 4)]
    #[case(4, 9, 1)]
    fn test_distance(
        test_input: String,
        #[case] start_node: u32,
        #[case] target_node: u32,
        #[case] expected_distance: u32,
    ) {
        let connection_map = create_connection_map(&parse(&test_input));
        let distance = node_distance(&connection_map, &start_node, &target_node);
        assert_eq!(distance, expected_distance)
    }

    #[rstest]
    fn test_find_point(test_input: String) {
        let parsed = parse(&test_input);
        let connection_map = create_connection_map(&parsed);

        let coord_1 = (11, 20);
        let coord_2 = (10, 22);
        let coord_3 = (12, 20);

        assert_eq!(
            find_point(&connection_map, coord_1, coord_2, coord_3, &7),
            Some((12, 22))
        );
    }
}
