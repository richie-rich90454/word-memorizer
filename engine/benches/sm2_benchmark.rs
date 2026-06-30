use criterion::{criterion_group, criterion_main, Criterion};
fn bench_sm2_review(c: &mut Criterion){
    let _=c;
}
criterion_group!(benches, bench_sm2_review);
criterion_main!(benches);
