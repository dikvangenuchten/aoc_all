use criterion::{Criterion, criterion_group, criterion_main};

// use aoc_2026::days::{day_01, read_day_input};
// use std::hint::black_box;
//
// fn benchmark_day_01(c: &mut Criterion) {
//     let input = read_day_input("01");
//     c.bench_function("day_01", |b| {
//         b.iter(|| day_01::solve_day(black_box(&input)))
//     });
// }

fn benchmark_placeholder(_c: &mut Criterion) {}

criterion_group!(benches, benchmark_placeholder);
criterion_main!(benches);
