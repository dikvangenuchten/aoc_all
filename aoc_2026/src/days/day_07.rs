use std::{
    collections::{HashMap, HashSet, VecDeque},
    str::FromStr,
};

pub fn solve_day(input_file: &str) -> ((u32, u32), (u32, u32)) {
    let mut parsed = parse(input_file).unwrap();
    let a = part_a(&mut parsed);
    let b = part_b(parsed);
    (a, b)
}
#[derive(Debug, PartialEq)]
pub struct ParseError;
#[derive(Debug, PartialEq, Clone)]
pub struct Instruction {
    id: String,
    location: Option<(u32, u32)>,
    operations: HashSet<Operation>,
}

impl Instruction {
    fn new(id: String) -> Self {
        Self {
            id,
            location: None,
            operations: HashSet::new(),
        }
    }

    fn get_id(&self) -> &str {
        &self.id
    }

    fn get_location(&self) -> Option<(u32, u32)> {
        if self.location.is_some() {
            return self.location;
        }
        for op in &self.operations {
            if let Some(loc) = op.get_location() {
                return Some(loc);
            }
        }
        None
    }

    fn add_op(&mut self, op: Operation) {
        if self.id == "WJB" {
            println!("Current ops: {:?}", self.get_operations());
            println!("Adding {op:?} to WJB");
        }
        if let Operation::Exact(x, y) = op {
            self.set_location((x, y))
        }
        self.operations.insert(op);
    }

    fn get_location_recursive(
        &self,
        mapped_instructions: &HashMap<String, Instruction>,
        cur_depth: u32,
        max_depth: u32,
    ) -> Option<(u32, u32)> {
        if let Some(loc) = self.get_location() {
            return Some(loc);
        }
        if cur_depth > max_depth {
            println!("Max depth reached");
            return None;
        }
        for op in &self.operations {
            let loc = match op {
                Operation::Exact(_, _) => panic!("Location should have been returned earlier"),
                Operation::Relative(other, x_offset, y_offset) => {
                    let other_loc = mapped_instructions.get(other)?.get_location_recursive(
                        mapped_instructions,
                        cur_depth + 1,
                        max_depth,
                    )?;

                    Some((
                        other_loc.0.strict_add_signed(*x_offset),
                        other_loc.1.strict_add_signed(*y_offset),
                    ))
                }
                Operation::Between(left, right) => {
                    let left_loc = mapped_instructions.get(left)?.get_location_recursive(
                        mapped_instructions,
                        cur_depth + 1,
                        max_depth,
                    )?;
                    let right_loc = mapped_instructions.get(right)?.get_location_recursive(
                        mapped_instructions,
                        cur_depth + 1,
                        max_depth,
                    )?;
                    Some((
                        (left_loc.0 + right_loc.0) / 2,
                        (left_loc.1 + right_loc.1) / 2,
                    ))
                }
                Operation::InLine(left, middle) => {
                    let left_loc = mapped_instructions.get(left)?.get_location_recursive(
                        mapped_instructions,
                        cur_depth + 1,
                        max_depth,
                    )?;
                    let middle_loc = mapped_instructions.get(middle)?.get_location_recursive(
                        mapped_instructions,
                        cur_depth + 1,
                        max_depth,
                    )?;

                    let x = (2 * middle_loc.0) - left_loc.0;
                    let y = (2 * middle_loc.1) - left_loc.1;

                    Some((x, y))
                }
            };
            if let Some(loc) = loc {
                return Some(loc);
            }
        }
        None
    }

    fn get_operation(&self) -> Operation {
        if self.operations.len() != 1 {
            println!("Warning get operation only returns one of the operations");
        }
        self.operations
            .iter()
            .next()
            .expect("At least one operation should be present")
            .clone()
    }

    fn get_operations(&self) -> HashSet<Operation> {
        self.operations.clone()
    }

    fn set_location(&mut self, location: (u32, u32)) {
        if let Some(cur_loc) = self.location {
            // println!("Warning updating location while it already exists");
            if cur_loc != location {
                panic!("Update location while already set and it is different")
            }
        } else {
            self.location = Some(location);
        }
    }
}

impl FromStr for Instruction {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((id, op)) = s.split_once(" is ") {
            let operation: Operation = op.parse().expect("Could not parse: {op}");

            return Ok(Self {
                id: id.into(),
                location: operation.get_location(),
                operations: HashSet::from([operation]),
            });
        }

        Err(ParseError)
    }
}

#[derive(Debug, PartialEq, Clone, Eq, Hash)]
enum Operation {
    Exact(u32, u32),
    Relative(String, i32, i32),
    Between(String, String),
    InLine(String, String),
}

impl FromStr for Operation {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.starts_with("at ")
            && let Some((x_coord, y_coord)) = s.strip_prefix("at ").unwrap_or(s).split_once(",")
        {
            return Ok(Operation::Exact(
                x_coord.parse().expect("Could not parse coord: {x_coord}"),
                y_coord.parse().expect("Could not parse coord: {y_coord}"),
            ));
        } else if let Some(between) = s.strip_prefix("between ")
            && let Some((left, right)) = between.split_once(" and ")
        {
            return Ok(Operation::Between(left.into(), right.into()));
        } else if let Some((location, other)) = s.split_once(" from ")
            && let Some((x, y)) = location.split_once(",")
        {
            return Ok(Operation::Relative(
                other.into(),
                x.parse().unwrap(),
                y.parse().unwrap(),
            ));
        }

        panic!("Unknown insturction: {}", s)
    }
}

impl Operation {
    fn get_location(&self) -> Option<(u32, u32)> {
        match self {
            Operation::Exact(x, y) => Some((*x, *y)),
            Operation::Relative(_, _, _) => None,
            Operation::Between(_, _) => None,
            Operation::InLine(_, _) => None,
        }
    }
}

pub fn part_a(instructions: &mut [Instruction]) -> (u32, u32) {
    let num_instructions = instructions.len();
    let mut map: HashMap<String, Instruction> = instructions.into_iter().fold(
        HashMap::<String, Instruction>::with_capacity(num_instructions),
        |mut h, n| {
            let op = n.get_operation();
            h.entry(n.id.clone()).or_insert(n.clone()).add_op(op);
            h
        },
    );

    let shovel_id = "SHOVEL";
    find_loc_recursive_with_update(&mut map, shovel_id, 100)
        .expect("Shovel should have a final location")
}

fn find_loc_recursive_with_update(
    mapped_instructions: &mut HashMap<String, Instruction>,
    cur_node: &str,
    max_depth: u32,
) -> Option<(u32, u32)> {
    if let Some(location) = mapped_instructions.get(cur_node)?.get_location() {
        return Some(location);
    };
    let location =
        mapped_instructions
            .get(cur_node)?
            .get_location_recursive(mapped_instructions, 0, 100)?;
    mapped_instructions
        .get_mut(cur_node)
        .expect("already used earlier")
        .set_location(location);
    Some(location)
}

fn recursive_path_traversal(
    map: &mut HashMap<String, Instruction>,
    cur_node: String,
    path: &mut Vec<String>,
) -> Option<(u32, u32)> {
    println!("Could not yet finish 7.2 :(");
    return Some((0, 0));
    if path.contains(&cur_node) {
        // Found loop
        return None;
    }
    let cur_ops = map
        .get(&cur_node)
        .expect(&format!("Cur node ({cur_node}) must be in map"))
        .get_operations();

    path.push(cur_node);
    for op in cur_ops {
        if let Some(loc) = match op {
            Operation::Exact(x, y) => Some((x, y)),
            Operation::Relative(other, x_off, y_off) => {
                if let Some((x, y)) = recursive_path_traversal(map, other, path) {
                    Some((
                        x.checked_add_signed(x_off).expect("Should not be negative"),
                        y.checked_add_signed(y_off).expect("Should not be negative"),
                    ))
                } else {
                    None
                }
            }
            Operation::Between(left_node, right_node) => {
                if let Some((l_x, l_y)) = recursive_path_traversal(map, left_node, path)
                    && let Some((r_x, r_y)) = recursive_path_traversal(map, right_node, path)
                {
                    Some((0, 0))
                } else {
                    None
                }
            }
            Operation::InLine(_, _) => todo!(),
        } {
            let cur_node = path.pop().expect("Cur node should be here");
            map.get_mut(&cur_node)
                .expect("Already tested")
                .set_location(loc);
            return Some(loc);
        }
    }
    path.pop();
    None
}

fn path_traversal(mut map: HashMap<String, Instruction>, target: &str) -> (u32, u32) {
    let mut path: Vec<&str> = vec![target];
    let target_loc = None;
    let cur_node = target;
    while target_loc.is_none() {
        let cur_node = path
            .pop()
            .expect("Path is empty, could not find final location");
    }

    target_loc.expect("Exited while loop, thus it must be some")
}

pub fn part_b(instructions: Vec<Instruction>) -> (u32, u32) {
    println!("Could not find 7.2 :(");
    return (0, 0);
    let num_instructions = instructions.len();
    let mut map: HashMap<String, Instruction> = instructions.into_iter().fold(
        HashMap::<String, Instruction>::with_capacity(num_instructions),
        |mut h, n| {
            let op = n.get_operation();
            h.entry(n.id.clone()).or_insert(n).add_op(op);
            h
        },
    );

    let id = "WJB";
    println!("{:?}", map.get(id));

    // Insert all IDs
    for id in map.keys().cloned().collect::<Vec<String>>() {
        for op in map.get(&id).expect("Looping over keys").get_operations() {
            match op {
                Operation::Exact(_, _) => (),
                Operation::Relative(other, _, _) => {
                    map.entry(other.clone()).or_insert(Instruction::new(other));
                }
                Operation::Between(l, r) => {
                    map.entry(l.clone()).or_insert(Instruction::new(l));
                    map.entry(r.clone()).or_insert(Instruction::new(r));
                }
                Operation::InLine(_, _) => todo!(),
            }
        }
    }

    // sanity check
    for (id, node) in map.iter() {
        assert_eq!(id, node.get_id());
    }

    let id = "X";
    println!("{:?}: {:?}", id, map.get(id));
    return path_traversal(map, id);

    return (0, 0);

    for id in map.keys().cloned().collect::<Vec<String>>() {
        // TODO Add reverse operations
        let instruction = map.get_mut(&id).expect("Looping over keys").clone();
        for op in instruction.get_operations() {
            match op {
                Operation::Exact(_, _) => (),
                Operation::Relative(other, x_off, y_off) => {
                    let inverse = Operation::Relative(id.clone(), -x_off, -y_off);
                    map.get_mut(&other).expect("Added earlier").add_op(inverse);
                    ()
                }
                Operation::Between(left, right) => {
                    map.get_mut(&left)
                        .expect("Added earlier")
                        .add_op(Operation::InLine(right.clone(), instruction.id.clone()));
                    map.get_mut(&right)
                        .expect("Added earlier")
                        .add_op(Operation::InLine(left, instruction.id.clone()));
                }
                Operation::InLine(left, middle) => {
                    map.get_mut(&middle)
                        .expect("Added earlier")
                        .add_op(Operation::Between(left, instruction.id.clone()));
                }
            }
        }
    }

    let id = "X";
    let mut ids: VecDeque<_> = map.keys().cloned().collect();
    while find_loc_recursive_with_update(&mut map, id, 100).is_none() {
        if let Some(id) = ids.pop_front()
            && find_loc_recursive_with_update(&mut map, &id, 10).is_none()
        {
            ids.push_back(id);
        }
    }

    let id = "WJB";
    println!("{:?}", map.get(id));
    let loc = find_loc_recursive_with_update(&mut map, id, 1000);
    println!("{id}: {:?}", loc);

    (0, 0)
}

fn parse(input: &str) -> Result<Vec<Instruction>, ParseError> {
    input.trim().lines().map(Instruction::from_str).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::days::{
        day_07::Operation::{Between, Exact, Relative},
        read_test_day_input,
    };
    use rstest::rstest;

    #[rstest]
    #[case("A is at 10606,13707", Instruction { id: "A".into(), location: Some((10606, 13707)), operations: HashSet::from([Exact(10606, 13707)])})]
    #[case("B is +17,-161 from A", Instruction { id: "B".into(), location: None, operations: HashSet::from([Relative("A".into(), 17, -161)])})]
    #[case("D is between E and B", Instruction { id: "D".into(), location: None, operations: HashSet::from([Between("E".into(), "B".into())])})]
    fn parse_instruction(#[case] input: &str, #[case] expected: Instruction) {
        assert_eq!(input.parse(), Ok(expected))
    }

    #[rstest]
    fn test_part_a() {
        let input_file = read_test_day_input("07");
        let mut parsed = parse(&input_file).unwrap();
        assert_eq!(part_a(&mut parsed), (10185, 13797));
    }

    #[rstest]
    fn test_part_b() {
        let input_file = read_test_day_input("07");
        let parsed = parse(&input_file).unwrap();
        assert_eq!(part_b(parsed), (0, 0));
    }
}
