#[derive(Debug, PartialEq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
use std::str::FromStr;

fn part1(input: &[Waypoint], program: &[Waypoint]) -> Vec<usize> {}

fn main() {
    use Waypoint::*;
    let input = include_str!("../input_small.txt");

    let input: Vec<Waypoint> = input
        .chars()
        .filter(|c| !c.is_whitespace()) // con esto filtramos el '\n'
        .map(|c| match c {
            'r' => Red,
            'b' => Blue,
            'v' => Violet,
            'y' => Yellow,
            'g' => Green,
            'o' => Orange,
            _ => panic!("Error bad waypoint color!!!"),
        })
        .collect();

    let result = part1(&input, &[Orange, Blue, Blue, Violet, Blue]);
    println!("{result:?}");
}

#[test]
fn case1() {
    use Waypoint::*;
    //assert_eq!(part1(&[Orange, Blue, Blue, Violet, Blue]), 16);
}
