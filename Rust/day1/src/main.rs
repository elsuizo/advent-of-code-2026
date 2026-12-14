use std::collections::HashMap;
use std::error::Error;

fn part1(input: &str) -> Result<usize, Box<dyn Error>> {
    let mut map: HashMap<usize, _> = HashMap::new();

    for line in input.lines() {
        *map.entry(line.parse()?).or_insert(0) += 1;
    }
    let mut result: Vec<_> = map.iter().collect();

    result.sort_by_key(|k| -k.1);

    Ok(result[0].0 * result[1].0 * result[2].0)
}

// NOTE(elsuizo: 2026-12-12): lo unico que cambia para la parte2 es la manera de que hacemos el
// sort
fn part2(input: &str) -> Result<usize, Box<dyn Error>> {
    let mut map: HashMap<usize, _> = HashMap::new();

    for line in input.lines() {
        *map.entry(line.parse()?).or_insert(0) += 1;
    }
    let mut result: Vec<_> = map.iter().collect();

    result.sort_by_key(|k| k.1);

    Ok(result[0].0 * result[1].0 * result[2].0)
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = include_str!("../input.txt");
    //let result = part1(input)?;
    let result = part2(input)?;

    println!("{result}");

    Ok(())
}
