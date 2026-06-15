#![warn(clippy::pedantic)]

use std::{
    cmp::Ordering,
    io::{self, Write},
};

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Hint {
    Gray,
    Yellow,
    Green,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Pattern {
    scores: [Hint; 5],
}

impl Pattern {
    const fn to_int(self) -> usize {
        let mut idx = 0;
        let mut i = 0;
        while i < 5 {
            idx *= 3;
            idx += match self.scores[i] {
                Hint::Gray => 0,
                Hint::Yellow => 1,
                Hint::Green => 2,
            };
            i += 1;
        }
        idx
    }

    const fn from_int(mut idx: usize) -> Self {
        let mut scores = [Hint::Gray; 5];
        let mut i = 4;
        loop {
            scores[i] = match idx % 3 {
                0 => Hint::Gray,
                1 => Hint::Yellow,
                _ => Hint::Green,
            };
            idx /= 3;
            if i == 0 {
                break;
            }
            i -= 1;
        }
        Pattern { scores }
    }
}

fn compare_patterns(a: Pattern, b: Pattern) -> Ordering {
    let a_greens = a.scores.iter().filter(|&&r| r == Hint::Green).count();
    let b_greens = b.scores.iter().filter(|&&r| r == Hint::Green).count();
    if a_greens != b_greens {
        return b_greens.cmp(&a_greens);
    }

    let a_yellows = a.scores.iter().filter(|&&r| r == Hint::Yellow).count();
    let b_yellows = b.scores.iter().filter(|&&r| r == Hint::Yellow).count();
    if a_yellows != b_yellows {
        return b_yellows.cmp(&a_yellows);
    }

    for i in 0..5 {
        let a_clue = a.scores[i] != Hint::Gray;
        let b_clue = b.scores[i] != Hint::Gray;
        if a_clue != b_clue {
            return if a_clue {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
    }

    Ordering::Equal
}

fn main() {
    let mut original: Vec<[u8; 5]> = include_str!("words.txt")
        .lines()
        .map(|line| line.to_lowercase().as_bytes().try_into().unwrap())
        .collect();
    original.sort_unstable();

    // The second and final heap allocation
    let mut words_pool: Vec<[u8; 5]> = original.clone();
    let mut active_len = words_pool.len();

    let mut turn: u8 = 1;
    loop {
        print!("\n[Turn {turn}] Enter a 5-letter guess: ");
        io::stdout().flush().unwrap();

        let mut guess = String::new();
        io::stdin().read_line(&mut guess).unwrap();
        let guess: [u8; 5] = if let Ok(bytes) = guess.trim().to_lowercase().as_bytes().try_into() {
            bytes
        } else {
            println!("Enter only five ASCII characters.");
            continue;
        };

        if original.binary_search(&guess).is_err() {
            println!("Guess a word that is in the word list!");
            continue;
        }

        let mut pattern_counts = [0_usize; 243];
        for &secret in words_pool.iter().take(active_len) {
            let pattern = calculate_pattern(guess, secret);
            pattern_counts[pattern.to_int()] += 1;
        }

        let mut best_idx = 0;
        let mut max_count = 0;

        for (idx, &count) in pattern_counts.iter().enumerate() {
            if count == 0 {
                continue;
            }

            match count.cmp(&max_count) {
                Ordering::Greater => {
                    max_count = count;
                    best_idx = idx;
                }
                Ordering::Equal => {
                    let pat_a = Pattern::from_int(idx);
                    let pat_b = Pattern::from_int(best_idx);
                    if compare_patterns(pat_a, pat_b) == Ordering::Greater {
                        best_idx = idx;
                    }
                }
                Ordering::Less => {}
            }
        }

        let best_pattern = Pattern::from_int(best_idx);

        let mut left = 0;
        for i in 0..active_len {
            if calculate_pattern(guess, words_pool[i]) == best_pattern {
                words_pool.swap(left, i);
                left += 1;
            }
        }

        active_len = left;
        print_pattern(best_pattern);

        if best_pattern.scores == [Hint::Green; 5] {
            println!("\nCongratulations! You forced the AI into a corner.");
            println!("You won in {turn} turns");
            break;
        }

        turn += 1;
    }
}

fn calculate_pattern(guess: [u8; 5], secret: [u8; 5]) -> Pattern {
    let mut result = [Hint::Gray; 5];
    let mut secret_used = [false; 5];
    let mut guess_used = [false; 5];

    for i in 0..5 {
        if guess[i] == secret[i] {
            result[i] = Hint::Green;
            guess_used[i] = true;
            secret_used[i] = true;
        }
    }

    for i in 0..5 {
        if guess_used[i] {
            continue;
        }
        for j in 0..5 {
            if !secret_used[j] && guess[i] == secret[j] {
                result[i] = Hint::Yellow;
                secret_used[j] = true;
                break;
            }
        }
    }

    Pattern { scores: result }
}

fn print_pattern(pattern: Pattern) {
    for res in pattern.scores {
        match res {
            Hint::Gray => print!("⬛"),
            Hint::Yellow => print!("🟨"),
            Hint::Green => print!("🟩"),
        }
    }
    println!();
}
