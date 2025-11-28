fn count_lucky_tickets(n: usize) -> u64 {
    // dp[i][s] — количество i-значных чисел с суммой цифр s
    let mut dp = vec![vec![0u64; 9 * n + 1]; n + 1];
    dp[0][0] = 1; // одно «число» длины 0 с суммой 0

    for i in 1..=n {
        for s in 0..=9 * n {
            for d in 0..=9 {
                if s >= d {
                    dp[i][s] += dp[i - 1][s - d];
                }
            }
        }
    }

    // Суммируем квадраты количеств для каждой суммы
    dp[n].iter().map(|x| x * x).sum()
}

fn main() {
    for i in 1..8 {
        println!("Количество {}-значных счастливых билетов: {}", 2 * i, count_lucky_tickets(i));
    }
}
