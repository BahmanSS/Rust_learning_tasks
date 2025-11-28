fn generate_subsets(n: usize) -> Vec<Vec<usize>> {
    let mut subsets = Vec::new();

    // Генерируем числа от 0 до 2^n - 1
    for i in 0..(1 << n) {
        let mut subset = Vec::new();
        for j in 0..n {
            if i & (1 << j) != 0 {
                subset.push(j);
            }
        }
        subsets.push(subset);
    }

    subsets
}

fn main() {
    let n = 4;
    let subsets = generate_subsets(n);

    println!("Все подмножества множества {{0, 1, ..., {} }}:", n - 1);
    for (i, subset) in subsets.iter().enumerate() {
        println!("{}: {:?}", i, subset);
    }
}
