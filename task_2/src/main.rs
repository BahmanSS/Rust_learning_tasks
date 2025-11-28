
fn count_combination(sum: i32) -> i32 {
    let mut count = 0;
    // Перебираем все комбинации трёх цифр (a, b, c), где a+b+c = sum
    for a in 0..10 {
        for b in 0..10 {
            let c : i32 = sum - a - b;
            if c >= 0 && c < 10 {
                count += 1;
            }
        }
    }
    count
}

fn count_happy_tickets() -> i32 {
    let mut res: i32 = 0;
    
    for i in 0..28 {
        let comb = count_combination(i);
        res +=  comb * comb;
    }
    res
}

fn main() {
    println!("Total count happy tickets: {}", count_happy_tickets());
}
