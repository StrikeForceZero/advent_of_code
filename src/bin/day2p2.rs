use std::iter::{Cycle, Iterator};
use std::str::Chars;
use thiserror::Error;
use advent_of_code::read_input;

#[derive(Error, Debug, PartialEq)]
enum ProcessError {
    #[error("invalid waypoint '{0}'")]
    InvalidWaypoint(char),
}

const WAYPOINTS: &str = "roygbv";

fn iter_waypoints() -> Cycle<Chars<'static>> {
    WAYPOINTS.chars().cycle()
}

fn is_valid_waypoint(waypoint: char) -> bool {
    WAYPOINTS.contains(waypoint)
}

fn sort_input(input: &str) -> Result<String, ProcessError> {
    let mut input = input.chars().into_iter().collect::<Vec<_>>();
    for &target in input.iter() {
        if !is_valid_waypoint(target) {
            return Err(ProcessError::InvalidWaypoint(target))
        }
    }
    input.sort_by(|&a, &b| {
        let find_distance = |a, b| process_inner([a, b])
            // SAFETY: unwraps covered by is_valid_waypoint above
            .unwrap();
        find_distance(b, a).cmp(&find_distance(a, b))
    });
    let input = input.into_iter().collect::<String>();
    Ok(input)
}

fn process_inner<T>(input: T) -> Result<usize, ProcessError> where T: IntoIterator<Item = char> {
    let mut waypoints = iter_waypoints()
        // skip the first one since we are already there
        .skip(1);
    let mut distance = 0;
    for target in input.into_iter() {
        if !is_valid_waypoint(target) {
            return Err(ProcessError::InvalidWaypoint(target));
        }
        distance += waypoints
            .position(|waypoint| waypoint == target)
            .unwrap() + 1;
    }
    Ok(distance)
}

fn process(input: &str) -> Result<usize, ProcessError> {
    process_inner(sort_input(input)?.chars())
}

fn main() -> anyhow::Result<()> {
    let input = read_input(2)?;
    let input = sort_input(&input)?;
    let result = process(&input)?;
    println!("{result}");
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test1() -> anyhow::Result<()> {
        assert_eq!(sort_input("vrvbvg"), Ok("rvvvbg".to_string()));
        assert_eq!(process("vrvbvg"), Ok(33));
        assert_eq!(process("groovyyoyo"), Ok(55));
        assert_eq!(process("roygbvroygbvroygbv"), Ok(103));
        Ok(())
    }
}