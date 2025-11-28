fn can_distribute_acquaintances(degrees: &[u32]) -> bool {
    let n = degrees.len() as u32;
    
    // Проверяем, что никто не хочет познакомиться больше, чем с N-1 людьми
    if degrees.iter().any(|&x| x >= n) {
        return false;
    }
    
    let total_degree_sum: u32 = degrees.iter().sum();
    total_degree_sum % 2 == 0
}

fn main() {
    println!("Запуск тестов...");

    assert!(can_distribute_acquaintances(&[1, 2, 1]), "Тест 1 провалился");

    assert!(can_distribute_acquaintances(&[0, 0, 0]), "Тест 2 провалился");

    assert!(!can_distribute_acquaintances(&[2, 2]), "Тест 3 провалился");

    assert!(!can_distribute_acquaintances(&[1, 2, 3]), "Тест 4 провалился");

    assert!(!can_distribute_acquaintances(&[1]), "Тест 5 провалился");

    assert!(!can_distribute_acquaintances(&[3, 1]), "Тест 6 провалился");

    assert!(can_distribute_acquaintances(&[]), "Тест 7 провалился");

    assert!(can_distribute_acquaintances(&[0]), "Тест 8 провалился");

    println!("Все тесты успешно пройдены!");
}
