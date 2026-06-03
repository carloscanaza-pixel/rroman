use criterion::{black_box, criterion_group, criterion_main, Criterion};
use roman::{to_roman, from_roman};

fn bench_to_roman(c: &mut Criterion) {
    c.bench_function("to_roman_1984", |b| b.iter(|| to_roman(black_box(1984))));
}

fn bench_from_roman(c: &mut Criterion) {
    c.bench_function("from_roman_MCMLXXXIV", |b| b.iter(|| from_roman(black_box("MCMLXXXIV"))));
}

criterion_group!(benches, bench_to_roman, bench_from_roman);
criterion_main!(benches);
