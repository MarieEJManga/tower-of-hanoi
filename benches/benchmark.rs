use criterion::{black_box, criterion_group, criterion_main, Criterion};
use tower_of_hanoi::{solve_slow, solve_fast};

fn bench_slow(n: u32) -> usize {
    let mut moves = Vec::new();
    solve_slow(n, 1, 3, 2, &mut moves);
    moves.len()
}

fn bench_fast(n: u32) -> usize {
    let moves = solve_fast(n);
    moves.len()
}

fn criterion_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("Hanoi Comparison");
    
    for n in [5, 10, 12].iter() {
        group.bench_function(format!("slow_recursive_n{}", n), |b| {
            b.iter(|| bench_slow(black_box(*n)))
        });
        
        group.bench_function(format!("fast_recursive_n{}", n), |b| {
            b.iter(|| bench_fast(black_box(*n)))
        });
    }
    
    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);