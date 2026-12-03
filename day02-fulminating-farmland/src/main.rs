use anyhow::{
    Context,
    Result,
};
use std::{
    fs,
    path::Path,
};

const COLORS: &str = "roygbv";

fn original_distance(program: &[usize]) -> usize {
    let mut current = 0;
    let mut laps = 0;
    for &next in program {
        if next <= current {
            laps += 1;
        }
        current = next;
    }
    laps * COLORS.len() + current
}

fn rearranged_distance(program: &[usize]) -> usize {
    let last = program.iter().copied().filter(|&color| color != 0).min();
    match last {
        Some(color) => (program.len() - 1) * COLORS.len() + color,
        None => program.len() * COLORS.len(),
    }
}

fn main() -> Result<()> {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let input = fs::read_to_string(&input_path)
        .with_context(|| format!("failed to read {}", input_path.display()))?;
    let mut program = Vec::new();

    for instruction in input.trim().chars() {
        let color = COLORS
            .find(instruction)
            .with_context(|| format!("invalid waypoint color: {instruction:?}"))?;
        program.push(color);
    }

    println!("{}", original_distance(&program));
    println!("{}", rearranged_distance(&program));
    Ok(())
}
