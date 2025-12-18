use std::{collections::HashSet, io::BufRead};

struct AdventOfCodePart1;
struct AdventOfCodePart2;

struct IdRange<'a, T> {
    start: &'a str,
    end: &'a str,
    phantom: std::marker::PhantomData<T>,
}

impl<'a> IdRange<'a, AdventOfCodePart1> {
    fn compute_invalid_ids(&self, sum: &mut usize) {
        let min = {
            if self.start.len() % 2 == 0 {
                let a = self.start[..self.start.len() / 2].parse().unwrap_or(0);
                let b = self.start[self.start.len() / 2..].parse().unwrap_or(0);
                if b > a {
                    a + 1
                } else {
                    a
                }
            } else {
                10_usize.pow(self.start.len() as u32 / 2)
            }
        };

        let max = {
            if self.end.len() % 2 == 0 {
                let a = self.end[..self.end.len() / 2].parse().unwrap_or(0);
                let b = self.end[self.end.len() / 2..].parse().unwrap_or(0);
                if b < a {
                    a - 1
                } else {
                    a
                }
            } else {
                10_usize.pow((self.end.len() as u32 - 1) / 2) - 1
            }
        };

        for i in min..=max {
            *sum += format!("{}{}", i, i)
                .parse::<usize>()
                .unwrap_or(0);
        }
    }
}

impl<'a> IdRange<'a, AdventOfCodePart2> {
    fn compute_invalid_ids(&self, sum: &mut usize) {
        let mut ident = HashSet::new();
        let start_digit_count = self.start.len();
        let end_digit_count = self.end.len();

        let start_number = self.start.parse::<usize>().unwrap();
        let end_number = self.end.parse::<usize>().unwrap();

        for window_size in 1..=(end_digit_count / 2) {
            let repeat_count_low = (start_digit_count.next_multiple_of(window_size) / window_size).max(2);
            let repeat_count_high = end_digit_count / window_size;
            for repeat_count in repeat_count_low..=repeat_count_high {
                let min = {
                    let a = self.start[..window_size].parse::<usize>().unwrap_or(0);
                    if repeat_count * window_size == start_digit_count {
                        a
                    } else {
                        let b = self.end[..window_size].parse::<usize>().unwrap_or(0);
                        a.min(b)
                    } 
                };

                for num in min.. {
                    let candidate = format!("{}", num).repeat(repeat_count).parse::<usize>().unwrap();
                    if candidate < start_number {
                        continue;
                    }
                    if candidate > end_number {
                        break;
                    }
                    if ident.contains(&candidate) {
                        continue;
                    }
                    ident.insert(candidate);
                    *sum += candidate;
                }
            }
        }
    }
}

fn main() -> std::io::Result<()> {
    let mut invalid_id_sum_part1 = 0;
    let mut invalid_id_sum_part2 = 0;

    for range in std::io::BufReader::new(std::fs::File::open("input.txt")?)
        .split(b',')
        .map(Result::unwrap)
    {
        let delimit = range.iter().position(|&c| c == b'-').unwrap();
        let start = std::str::from_utf8(&range[..delimit]).unwrap();
        let end = std::str::from_utf8(&range[delimit + 1..]).unwrap();
        IdRange::<AdventOfCodePart1> { 
            start, 
            end,
            phantom: std::marker::PhantomData
        }
        .compute_invalid_ids(&mut invalid_id_sum_part1);
        
        IdRange::<AdventOfCodePart2> { 
            start, 
            end,
            phantom: std::marker::PhantomData
        }
        .compute_invalid_ids(&mut invalid_id_sum_part2);
    }

    println!("Sum of invalid IDs Part 1: {}", invalid_id_sum_part1);
    println!("Sum of invalid IDs Part 2: {}", invalid_id_sum_part2);

    Ok(())
}
