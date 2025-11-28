
// S = 1/1! + 1/2! + ... + 1/k!
fn sum(k: u64) -> f64 {
    let mut sum = 0.0;
    let mut factorial = 1.0;

    for i in 1..=k {
        factorial *= i as f64;
        sum += 1.0 / factorial;
    }

    sum
}

fn main() {
    let k: [u64;4] = [1,5,15,22];
    for i in k {
        println!("For {i}, summ equal: {}", sum(i));
    }
}
