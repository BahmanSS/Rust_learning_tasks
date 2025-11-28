use std::collections::HashSet;

fn generate_permutations(nums: &mut Vec<i32>, start: usize, result: &mut HashSet<Vec<i32>>) {
    if start == nums.len() {
        result.insert(nums.clone());
        return;
    }
    
    for i in start..nums.len() {
        nums.swap(start, i);
        generate_permutations(nums, start + 1, result);
        nums.swap(start, i);
    }
}

fn get_all_unique_permutations(nums: Vec<i32>) -> Vec<Vec<i32>> {
    let mut result = HashSet::new();
    let mut nums = nums;
    generate_permutations(&mut nums, 0, &mut result);
    result.into_iter().collect()
}

fn main() {
    let nums = vec![1, 2, 3, 3];
    let permutations = get_all_unique_permutations(nums);
    
    println!("Все уникальные перестановки:");
    for perm in &permutations {
        println!("{:?}", perm);
    }
    println!("Количество уникальных перестановок: {}", permutations.len());
}
