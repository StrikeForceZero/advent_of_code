mod data {
    use std::collections::HashMap;
    use thiserror::Error;

    #[derive(Error, Debug, Eq, PartialEq)]
    pub enum BottomXReaderError {
        #[error("reader empty")]
        Empty,
        #[error("requested {requested} but only {available} available")]
        InsufficientNumberOfItems { requested: usize, available: usize },
    }

    #[derive(Debug, Default, Clone)]
    pub struct TopX {
        counts: HashMap<u16, u32>,
    }

    impl TopX {
        pub fn add(&mut self, num: u16) {
            let entry = self.counts.entry(num).or_default();
            *entry += 1;
        }
        pub fn process<const N: usize>(&self) -> Result<[u16; N], BottomXReaderError> {
            if self.counts.is_empty() {
                return Err(BottomXReaderError::Empty);
            }
            let mut counts = self
                .counts
                .iter()
                // x86_64 targets: copying each pair halves its size in the sort vector:
                //  (u16, u32) takes 8 bytes including padding, versus 16 for (&u16, &u32).
                .map(|(&key, &count)| (key, count))
                .collect::<Vec<_>>();
            
            counts.sort_by(|(_, a), (_, b)| a.cmp(b));

            let top_vec = counts
                .into_iter()
                .map(|(k, _)| k)
                .take(N)
                .collect::<Vec<u16>>();
            top_vec.try_into().map_err(|items: Vec<u16>| {
                BottomXReaderError::InsufficientNumberOfItems {
                    requested: N,
                    available: items.len(),
                }
            })
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_top_x_process_1() -> anyhow::Result<()> {
            let mut top = TopX::default();
            top.add(1);
            top.add(2);
            top.add(1);
            top.add(3);
            // instructions don't mention that we need a tie-breaker or deterministic ordering
            assert!(matches!(top.process::<1>()?, [2] | [3]));
            Ok(())
        }

        #[test]
        fn test_top_x_process_2() -> anyhow::Result<()> {
            let mut top = TopX::default();
            top.add(1);
            top.add(2);
            top.add(1);
            top.add(3);
            // instructions don't mention that we need a tie-breaker or deterministic ordering
            assert!(matches!(top.process::<2>()?, [2, 3] | [3, 2]));
            Ok(())
        }

        #[test]
        fn test_top_x_process_empty() -> anyhow::Result<()> {
            let top = TopX::default();
            assert_eq!(top.process::<1>(), Err(BottomXReaderError::Empty));
            Ok(())
        }

        #[test]
        fn test_top_x_process_insufficient_number_of_items() -> anyhow::Result<()> {
            let mut top = TopX::default();
            top.add(1);
            assert_eq!(
                top.process::<2>(),
                Err(BottomXReaderError::InsufficientNumberOfItems {
                    requested: 2,
                    available: 1,
                })
            );
            Ok(())
        }
    }
}

fn process(
    lines: impl Iterator<Item = std::io::Result<String>>,
) -> anyhow::Result<([u16; 3], u64)> {
    let mut top_x = data::TopX::default();
    for line in lines {
        let num = line?.parse()?;
        top_x.add(num);
    }
    let top3_result = top_x.process::<3>()?;
    let mul_result: u64 = top3_result.into_iter().map(u64::from).product();
    Ok((top3_result, mul_result))
}

fn main() -> anyhow::Result<()> {
    let lines = advent_of_code::read_input_lines(1);
    let (top3_result, mul_result) = process(lines)?;
    println!("{:?} = {:?}", top3_result, mul_result);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufRead;

    #[test]
    fn test_part1_example() -> anyhow::Result<()> {
        const SAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(process(SAMPLE.as_bytes().lines())?, ([55, 45, 78], 193050));
        Ok(())
    }
}
