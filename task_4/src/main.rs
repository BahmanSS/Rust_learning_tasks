fn can_split_into_two_piles(weights: &[u32]) -> Option<(u32, u32)> {
    let total_weight: u32 = weights.iter().sum();
    let half_weight = total_weight / 2;

    // dp[i] = true, если можно набрать вес i из имеющихся камней
    let mut dp = vec![false; (half_weight + 1) as usize];
    dp[0] = true; // можно набрать вес 0 (не брать камни)

    for &weight in weights {
        for j in (weight..=half_weight).rev() {
            if dp[(j - weight) as usize] {
                dp[j as usize] = true;
            }
        }
    }

    // Ищем максимальный вес, который можно набрать (не превышая half_weight)
    let mut pile1_weight = 0;
    for i in (0..=half_weight).rev() {
        if dp[i as usize] {
            pile1_weight = i;
            break;
        }
    }

    let pile2_weight = total_weight - pile1_weight;

    // Проверяем условие (веса куч должны отличаться не более чем в 2 раза)
    if pile2_weight <= 2 * pile1_weight && pile1_weight <= 2 * pile2_weight {
        Some((pile1_weight, pile2_weight))
    } else {
        None
    }
}

fn main() {
    // Примеры для проверки
    // отличия не более чем в 2 раза
    assert_eq!(
        can_split_into_two_piles(&[1, 2, 3]),
        Some((3, 3))
    );

    assert_eq!(
        can_split_into_two_piles(&[1, 1, 1, 10]),
        None
    );

    assert_eq!(
        can_split_into_two_piles(&[1, 2]),
        Some((1, 2))
    );

    assert_eq!(
        can_split_into_two_piles(&[1, 100]),
        None
    );

    assert_eq!(
        can_split_into_two_piles(&[5, 5, 5, 5]),
        Some((10, 10))
    );
    
    assert_eq!(
        can_split_into_two_piles(&[1, 2, 3, 4, 5, 31]),
        None 
    );

    println!("Все тесты пройдены!");
}
