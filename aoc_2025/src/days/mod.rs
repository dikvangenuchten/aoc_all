use std::fs;
use reqwest;

pub mod day_01;
pub mod day_02;
pub mod day_03;
pub mod day_04;
pub mod day_05;
pub mod day_06;
pub mod day_07;
pub mod day_08;
pub mod day_09;
pub mod day_10;
pub mod day_11;
pub mod day_12;

pub fn solve_days() {
    let start = std::time::Instant::now();
    println!("Solving Advent of Code 2025:");
    timeit_day(1, || day_01::solve_day(&read_day_input("01")));
    timeit_day(2, || day_02::solve_day(&read_day_input("02")));
    timeit_day(3, || day_03::solve_day(&read_day_input("03")));
    timeit_day(4, || day_04::solve_day(&read_day_input("04")));
    timeit_day(5, || day_05::solve_day(&read_day_input("05")));
    timeit_day(6, || day_06::solve_day(&read_day_input("06")));
    timeit_day(7, || day_07::solve_day(&read_day_input("07")));
    timeit_day(8, || day_08::solve_day(&read_day_input("08")));
    timeit_day(9, || day_09::solve_day(&read_day_input("09")));
    timeit_day(10, || day_10::solve_day(&read_day_input("10")));
    timeit_day(11, || day_11::solve_day(&read_day_input("11")));
    timeit_day(12, || day_12::solve_day(&read_day_input("12")));
    let duration = start.elapsed();
    println!("Total time: {:.2?}", duration);
}

fn timeit_day<F: FnOnce() -> R, R: std::fmt::Debug>(i: u8, f: F) {
    let start = std::time::Instant::now();
    let result = f();
    let duration = start.elapsed();
    let result_string = format!("Day {i}: {result:?}");
    println!("{result_string:60}  (took: {:.2?})", duration);
}

fn get_day_input_if_not_exists(day: &str) -> String {
    let session_cookie = std::env::var("AOC_COOKIE").expect("AOC_SESSION environment variable not set");
    let url = format!("https://adventofcode.com/2025/day/{}/input", day.parse::<u32>().expect("Day should be a number"));
    println!("Fetching input for day {} from {}", day, url);
    let client = reqwest::blocking::Client::new();
    let response = client
        .get(&url)
        .header("Cookie", format!("session={}", session_cookie))
        .header("User-Agent", "github.com/dikvangenuchten/aoc_all")
        .send()
        .expect("Failed to send request");

    if response.status().is_success() {
        let text = response.text().expect("Failed to read response text");
        fs::create_dir_all("inputs").expect("Failed to create inputs directory");
        let file_path = format!("inputs/{}.txt", day);
        fs::write(&file_path, &text).expect("Failed to write input file");
        return text;
    } else {
        panic!("Failed to fetch input for day {}: HTTP {}", day, response.status());
    }
}

pub fn read_day_input(day: &str) -> String {
    let file_path = format!("inputs/{day}.txt");
    if !std::path::Path::new(&file_path).exists() {
        return get_day_input_if_not_exists(day);
    }
    fs::read_to_string(&file_path).unwrap_or_else(|_| panic!("Could not load: {file_path}"))
}

pub fn read_test_day_input(day: &str) -> String {
    let file_path = format!("test_inputs/test_{day}.txt");
    fs::read_to_string(&file_path).unwrap_or_else(|_| panic!("Could not load: {file_path}"))
}
