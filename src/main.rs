#![warn(clippy::pedantic)]

use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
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

impl Ord for Pattern {
    fn cmp(&self, other: &Self) -> Ordering {
        let self_greens = self.scores.iter().filter(|&&r| r == Hint::Green).count();
        let other_greens = other.scores.iter().filter(|&&r| r == Hint::Green).count();
        if self_greens != other_greens {
            return other_greens.cmp(&self_greens);
        }

        let self_yellows = self.scores.iter().filter(|&&r| r == Hint::Yellow).count();
        let other_yellows = other.scores.iter().filter(|&&r| r == Hint::Yellow).count();
        if self_yellows != other_yellows {
            return other_yellows.cmp(&self_yellows);
        }

        for i in 0..5 {
            let self_is_clue = self.scores[i] != Hint::Gray;
            let other_is_clue = other.scores[i] != Hint::Gray;

            if self_is_clue != other_is_clue {
                if self_is_clue {
                    return Ordering::Less;
                }

                return Ordering::Greater;
            }
        }

        Ordering::Equal
    }
}

impl PartialOrd for Pattern {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn main() {
    let original: HashSet<[u8; 5]> = include_str!("words.txt")
        .lines()
        .map(|line| line.to_lowercase().as_bytes().try_into().unwrap())
        .collect();

    let mut words_pool: Vec<[u8; 5]> = original.iter().copied().collect();
    let mut active_len = words_pool.len();

    let mut turn: u8 = 1;
    loop {
        let remaining_words = &words_pool[0..active_len];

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

        if !&original.contains(&guess) {
            println!("Guess a word that is in the word list!");
            continue;
        }

        let mut pattern_counts: HashMap<Pattern, usize> = HashMap::new();
        for secret in remaining_words {
            let pattern = calculate_pattern(guess, *secret);
            *pattern_counts.entry(pattern).or_default() += 1;
        }

        let (best_pattern, _) = pattern_counts
            .into_iter()
            .max_by(|(pattern_a, count_a), (pattern_b, count_b)| {
                let size_cmp = count_a.cmp(count_b);
                if size_cmp == Ordering::Equal {
                    pattern_a.cmp(pattern_b)
                } else {
                    size_cmp
                }
            })
            .unwrap();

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
