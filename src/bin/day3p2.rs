use thiserror::Error;
use advent_of_code::read_input;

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
    input.lines().map(|row| row.chars().map(TryFrom::try_from).collect()).collect()
}


fn process_inner(input: Vec<Vec<Tile>>) -> usize {
    let Some(first_row) = input.first() else {
        return 0;
    };

    let width = first_row.len();
    let height = input.len();

    assert!(
        input.iter().all(|row| row.len() == width),
        "invalid grid"
    );

    let mut count = 0;

    for y in 0..height {
        for x in 0..width {
            if input[y][x] != Tile::Filled {
                continue;
            }

            for y2 in y..height {
                for x2 in (x+1)..width {
                    if input[y2][x2] != Tile::Filled {
                        continue;
                    }
                    
                    let y_offset = y2 - y;
                    let x_offset = x2 - x;
                    
                    let y3 = y2 + x_offset;
                    let Some(x3) = x2.checked_sub(y_offset) else {
                        continue;
                    };

                    let y4 = y + x_offset;
                    let Some(x4) = x.checked_sub(y_offset) else {
                        continue;
                    };
                    
                    if [x3, x4].iter().any(|&z| !(0..width).contains(&z)) || [y3, y4].iter().any(|&z| !(0..height).contains(&z)) {
                        continue;
                    }
                    
                    if input[y3][x3] == Tile::Filled
                        && input[y4][x4] == Tile::Filled
                    {
                        count += 1;
                    }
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
               "),
               Ok(1)
            );

        assert_eq!(
            process_trimmed(
                "
.#...
....#
.....
#....
...#.
               "),
            Ok(1)
        );
        
        assert_eq!(
            process_trimmed(
                "
....#..
.......
#......
.......
......#
.......
..#....
               "),
            Ok(1)
        );

        assert_eq!(
            process_trimmed(
                "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
               "),
            Ok(6)
        );

        assert_eq!(
            process_trimmed(
                "
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
               "),
            Ok(6)
        );

        assert_eq!(
            process_trimmed(
                "
#.###
.##.#
##.##
.#.#.
.##.#
               "),
            Ok(5)
        );

        assert_eq!(
            process_trimmed(
                "
#######
#######
#######
#######
#######
#######
#######
               "),
            Ok(196)
        );
        
        Ok(())
    }
}
