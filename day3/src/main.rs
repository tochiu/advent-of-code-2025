use std::io::BufRead;

#[derive(Default, Debug)]
struct JoltageAggregator {
    size: usize,
    sum: u64,
}

impl JoltageAggregator {
    fn new(size: usize) -> Self {
        JoltageAggregator { size, sum: 0 }
    }

    fn consume(&mut self, mut line: &[u8]) {

        let mut value = 0;

        for digits_ahead in (0..self.size).rev() {
            let digit_window = &line[..line.len() - digits_ahead];
            let (index, max_digit) = digit_window
                .iter()
                .enumerate()
                .fold((0, 0), |(max_index, max_val), (index, &val)| {
                    if val > max_val {
                        (index, val)
                    } else {
                        (max_index, max_val)
                    }
                });
            value += (max_digit - b'0') as u64 * 10u64.pow(digits_ahead as u32);
            line = &line[index + 1..];
        }

        self.sum += value;
    }

    fn result(&self) -> u64 {
        self.sum
    }
}

fn main() -> std::io::Result<()> {
    let mut aggregator_part1 = JoltageAggregator::new(2);
    let mut aggregator_part2 = JoltageAggregator::new(12);

    for line in std::io::BufReader::new(std::fs::File::open("input.txt")?).lines().map(Result::unwrap) {
        aggregator_part1.consume(line.as_bytes());
        aggregator_part2.consume(line.as_bytes());
    }

    println!("Part 1: {}", aggregator_part1.result());
    println!("Part 2: {}", aggregator_part2.result());

    Ok(())
}
