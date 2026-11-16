use std::time::Instant;

fn somme(n: u64) -> u64 {
    let mut sum = 0;
    for i in 1..n {
        sum += i
    }
    sum
}

fn test(n: u32) {
    let t1 = Instant::now();
    let res = somme(10u64.pow(n));
    let t2 = Instant::now();
    let dt = t2 - t1;
    println!(
        "Temps: {}s, pour n = 10^{}, résultat : {}",
        dt.as_secs_f64(),
        n,
        res
    );
}

fn main() {
    for i in 1..10 {
        test(i);
    }
}
