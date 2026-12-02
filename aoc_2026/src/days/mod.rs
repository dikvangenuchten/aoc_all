use std::fs;

pub mod day_01;

pub fn solve_days() {
    let start = std::time::Instant::now();
    println!("Solving Advent of Code 2026:");
    timeit_day(1, || day_01::solve_day(&read_day_input("01")));
    let duration = start.elapsed();
    println!("Total time: {:.2?}", duration);
}

#[allow(dead_code)]
fn timeit_day<F: FnOnce() -> R, R: std::fmt::Debug>(i: u8, f: F) {
    let start = std::time::Instant::now();
    let result = f();
    let duration = start.elapsed();
    let result_string = format!("Day {i}: {result:?}");
    println!("{result_string:60}  (took: {:.2?})", duration);
}

pub fn read_day_input(day: &str) -> String {
    let file_path = format!("inputs/{day}.txt");
    fs::read_to_string(&file_path).unwrap_or_else(|_| panic!("Could not load: {file_path}"))
}

pub fn read_test_day_input(day: &str) -> String {
    let file_path = format!("test_inputs/test_{day}.txt");
    fs::read_to_string(&file_path).unwrap_or_else(|_| panic!("Could not load: {file_path}"))
}
