use criterion::{criterion_group, criterion_main, Criterion};
use ruston::vm;

fn criterion_benchmark(c: &mut Criterion) {
    // recursive fibonacci
    let mut vm = vm::VM::new();
    vm.read_bytecode_file("fibo");
    c.bench_function("vm fibonacci", |b| {
        b.iter(|| {
            vm.run();
        })
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
