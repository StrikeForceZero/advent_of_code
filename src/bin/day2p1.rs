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

fn process(input: &str) -> Result<usize, ProcessError> {
    let mut waypoints = iter_waypoints()
        // skip the first one since we are already there
        .skip(1);
    let mut distance = 0;
    for target in input.chars() {
        if !is_valid_waypoint(target) {
            return Err(ProcessError::InvalidWaypoint(target));
        }
        distance += waypoints
            .position(|waypoint| waypoint == target)
            .unwrap() + 1;
    }
    Ok(distance)
}

fn main() -> anyhow::Result<()> {
    let result = process(&read_input(2)?)?;
    println!("{result}");
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test1() -> anyhow::Result<()> {
        assert_eq!(process("r"), Ok(6));
        assert_eq!(process("rr"), Ok(12));
        assert_eq!(process("rrr"), Ok(18));
        assert_eq!(process("roygbv"), Ok(11));
        assert_eq!(process("vbgyor"), Ok(30));
        assert_eq!(process("vvvvvv"), Ok(35));
        Ok(())
    }
}