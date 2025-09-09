use std::{fs::read_to_string, io, iter, vec};

fn run() -> Result<(), io::Error> {
    let input_str = read_to_string("./input.txt")?;

    let (left, right) = input_str
        .split("\n")
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (a, b) = line.split_once("   ").unwrap();

            (a.parse::<u32>().unwrap(), b.parse::<u32>().unwrap())
        })
        .fold((vec![], vec![]), |(mut a_acc, mut b_acc), (a, b)| {
            a_acc.push(a);
            b_acc.push(b);

            (a_acc, b_acc)
        });

    let (left_sorted, right_sorted) = {
        let mut left_sorted = left.clone();
        let mut right_sorted = right.clone();

        left_sorted.sort_unstable();
        right_sorted.sort_unstable();

        (left_sorted, right_sorted)
    };

    let total_distance = iter::zip(left_sorted, right_sorted)
        .map(|(a, b)| a.abs_diff(b))
        .sum::<u32>();

    println!("Total distance: {}", total_distance);

    let similarity_score = left.iter().map(|n| {
        let occurrences = right.iter().filter(|&&m| m == *n).count() as u32;
        n * occurrences
    }).sum::<u32>();

    println!("Similarity score: {}", similarity_score);

    Ok(())
}

fn main() {
    run().unwrap();
}
