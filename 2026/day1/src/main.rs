use std::collections::HashMap;

fn main() {
    let input = include_str!("./input");

    let ids: Vec<usize> = input
        .trim()
        .lines()
        .map(|line| line.parse().unwrap())
        .collect();

    let (part2, part1) = three_common_multiple(&ids);

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}

fn three_common_multiple(ids: &[usize]) -> (usize, usize) {
    let mut ids_count_map = HashMap::<usize, usize>::new();

    for &id in ids {
        *ids_count_map.entry(id).or_insert(0) += 1;
    }

    let mut ids_count = ids_count_map.iter().collect::<Vec<_>>();

    ids_count.sort_by_key(|&(_, count)| count);
    let least_common_product = ids_count[..3].iter().map(|&(id, _)| id).product();
    let most_common_product = ids_count[ids_count.len() - 3..]
        .iter()
        .map(|&(id, _)| id)
        .product();

    (least_common_product, most_common_product)
}
