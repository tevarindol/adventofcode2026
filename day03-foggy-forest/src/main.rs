use anyhow::{
    Context,
    Result,
    ensure,
};
use std::{
    fs,
    path::Path,
};

fn count_squares(grid: &[&[u8]]) -> (usize, usize) {
    let mut trees = Vec::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell == b'#' {
                trees.push((x, y));
            }
        }
    }

    let mut aligned = 0;
    let mut total = 0;
    for (index, &(x, y)) in trees.iter().enumerate() {
        for &(right_x, right_y) in &trees[index + 1..] {
            if right_x <= x {
                continue;
            }
            let dx = right_x - x;
            let dy = right_y - y;

            if dy <= x
                && right_y + dx < grid.len()
                && grid[y + dx][x - dy] == b'#'
                && grid[right_y + dx][right_x - dy] == b'#'
            {
                total += 1;
                if dy == 0 {
                    aligned += 1;
                }
            }
        }
    }
    (aligned, total)
}

fn main() -> Result<()> {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("input.txt");
    let input = fs::read_to_string(&input_path)
        .with_context(|| format!("failed to read {}", input_path.display()))?;
    let grid: Vec<_> = input
        .trim_end_matches(['\r', '\n'])
        .lines()
        .map(str::as_bytes)
        .collect();
    let width = grid.first().map_or(0, |row| row.len());
    for (y, row) in grid.iter().enumerate() {
        ensure!(row.len() == width, "unexpected width on row {}", y + 1);
        ensure!(
            row.iter().all(|&cell| matches!(cell, b'#' | b'.')),
            "invalid cell on row {}",
            y + 1
        );
    }

    let (aligned, total) = count_squares(&grid);
    println!("{aligned}");
    println!("{total}");
    Ok(())
}
