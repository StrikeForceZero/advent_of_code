use advent_of_code::read_input;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Empty,
    Filled,
}

#[derive(Error, Debug, Clone, PartialEq, Eq)]
enum TileTryFromCharError {
    #[error("unexpected tile character '{0}'")]
    UnexpectedTile(char),
}

impl TryFrom<char> for Tile {
    type Error = TileTryFromCharError;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Tile::Empty),
            '#' => Ok(Tile::Filled),
            _ => Err(TileTryFromCharError::UnexpectedTile(value)),
        }
    }
}

fn map_input(input: &str) -> Result<Vec<Vec<Tile>>, TileTryFromCharError> {
    input
        .lines()
        .map(|row| row.chars().map(TryFrom::try_from).collect())
        .collect()
}

fn process_inner(input: Vec<Vec<Tile>>) -> usize {
    let Some(first_row) = input.first() else {
        return 0;
    };

    let width = first_row.len();
    let height = input.len();

    assert!(input.iter().all(|row| row.len() == width), "invalid grid");

    let mut count = 0;

    for y in 0..height {
        for x in 0..width {
            if input[y][x] != Tile::Filled {
                continue;
            }

            let limit = (width - x).min(height - y);

            for side in 1..limit {
                if input[y][x + side] == Tile::Filled
                    && input[y + side][x] == Tile::Filled
                    && input[y + side][x + side] == Tile::Filled
                {
                    count += 1;
                }
            }
        }
    }

    count
}

fn process(input: &str) -> Result<usize, TileTryFromCharError> {
    Ok(process_inner(map_input(input)?))
}

fn main() -> anyhow::Result<()> {
    let input = read_input(3)?;
    let result = process(&input)?;
    println!("{result}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process_trimmed(input: &str) -> Result<usize, TileTryFromCharError> {
        process(input.trim())
    }

    #[test]
    fn test_process() -> anyhow::Result<()> {
        assert_eq!(
            process_trimmed(
                "
#...#
.....
.....
.....
#...#
               "
            ),
            Ok(1)
        );

        assert_eq!(
            process_trimmed(
                "
#.###
.##.#
##.##
.#.#.
.##.#
               "
            ),
            Ok(1)
        );

        assert_eq!(
            process_trimmed(
                "
#..#
.##.
.##.
#..#
               "
            ),
            Ok(2)
        );

        assert_eq!(
            process_trimmed(
                "
#...#
.....
..#.#
.....
#.#.#
               "
            ),
            Ok(2)
        );

        assert_eq!(
            process_trimmed(
                "
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
               "
            ),
            Ok(2)
        );

        assert_eq!(
            process_trimmed(
                "
.##..
.##.#
.....
#.##.
..##.
               "
            ),
            Ok(2)
        );

        assert_eq!(
            process_trimmed(
                "
#.#.#
.....
#.#.#
.....
#.#.#
               "
            ),
            Ok(5)
        );

        assert_eq!(
            process_trimmed(
                "
#####
#####
#####
#####
#####
               "
            ),
            Ok(30)
        );

        Ok(())
    }
}
