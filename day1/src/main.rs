use std::{io::BufRead, u32};

struct AdventOfCodePart1;
struct AdventOfCodePart2;


#[derive(Copy, Clone)]
enum DialDirection {
    Left,
    Right,
}

struct Dial<T> {
    position: u32,
    zeros: u32,
    phantom: std::marker::PhantomData<T>,
}

impl<T> Dial<T> {
    fn new() -> Self {
        Dial {
            position: (u32::MAX / 2).next_multiple_of(100) + 50,
            zeros: 0,
            phantom: std::marker::PhantomData,
        }
    }

    fn zeros(&self) -> u32 {
        self.zeros
    }
}

impl Dial<AdventOfCodePart1> {
    fn turn(&mut self, direction: DialDirection, amount: u32) {
        match direction {
            DialDirection::Left => self.position -= amount,
            DialDirection::Right => self.position += amount,
        }

        if self.position % 100 == 0 {
            self.zeros += 1;
        }
    }
}

impl Dial<AdventOfCodePart2> {
    fn turn(&mut self, direction: DialDirection, amount: u32) {
        let delta = self.position % 100;

        match direction {
            DialDirection::Left => {
                self.position -= amount;
                self.zeros += ((100 - delta) % 100 + amount) / 100;
            }
            DialDirection::Right => {
                self.position += amount;
                self.zeros += (delta + amount) / 100;
            }
        }
    }
}

fn main() -> std::io::Result<()> {
    let mut dial1 = Dial::<AdventOfCodePart1>::new();
    let mut dial2 = Dial::<AdventOfCodePart2>::new();

    for line in std::io::BufReader::new(std::fs::File::open("input.txt")?)
        .lines()
        .map(Result::unwrap)
    {
        let direction = match line.chars().next().unwrap() {
            'L' => DialDirection::Left,
            'R' => DialDirection::Right,
            _ => unreachable!(),
        };

        let amount: u32 = match line[1..].parse() {
            Ok(num) => num,
            Err(_) => unreachable!(),
        };

        dial1.turn(direction, amount);
        dial2.turn(direction, amount);
    }

    println!("Part 1: {}", dial1.zeros());
    println!("Part 2: {}", dial2.zeros());

    Ok(())
}
