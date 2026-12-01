use anyhow::{
    Context,
    Result,
};
use std::{
    cmp::Reverse,
    collections::HashMap,
    fs,
    path::Path,
};

fn product_of_most_common_ids(ids_by_frequency: &[i64]) -> i64 {
    ids_by_frequency.iter().take(3).product()
}

fn product_of_least_common_ids(ids_by_frequency: &[i64]) -> i64 {
    ids_by_frequency.iter().rev().take(3).product()
}

fn main() -> Result<()> {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let input = fs::read_to_string(&input_path)
        .with_context(|| format!("failed to read {}", input_path.display()))?;
    let mut counts = HashMap::new();
    let mut ids_by_frequency = Vec::new();

    for token in input.split_whitespace() {
        let id = token
            .parse::<i64>()
            .with_context(|| format!("invalid ID: {token:?}"))?;
        let count = counts.entry(id).or_insert_with(|| {
            ids_by_frequency.push(id);
            0
        });
        *count += 1;
    }

    ids_by_frequency.sort_by_key(|id| Reverse(counts[id]));

    println!("{}", product_of_most_common_ids(&ids_by_frequency));
    println!("{}", product_of_least_common_ids(&ids_by_frequency));
    Ok(())
}
