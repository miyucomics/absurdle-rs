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
    let original: HashSet<&str> = include_str!("words.txt").lines().collect();
    let mut possible_words: HashSet<&str> = original.clone();

    let mut turn: u8 = 1;
    loop {
        print!("\n[Turn {turn}] Enter a 5-letter guess: ");
        io::stdout().flush().unwrap();

        let mut guess = String::new();
        io::stdin().read_line(&mut guess).unwrap();
        let guess = guess.trim().to_lowercase();

        if !&original.contains(guess.as_str()) {
            println!("Guess a word that is in the word list!");
            continue;
        }

        let mut buckets: HashMap<Pattern, HashSet<&str>> = HashMap::new();

        for secret_word in &possible_words {
            let pattern = calculate_pattern(&guess, secret_word);
            buckets.entry(pattern).or_default().insert(secret_word);
        }

        let (best_pattern, remaining_words) = buckets
            .into_iter()
            .max_by(|(pattern_a, bucket_a), (pattern_b, bucket_b)| {
                let size_cmp = bucket_a.len().cmp(&bucket_b.len());
                if size_cmp == Ordering::Equal {
                    pattern_a.cmp(pattern_b)
                } else {
                    size_cmp
                }
            })
            .unwrap();

        possible_words = remaining_words;
        print_pattern(best_pattern);

        if best_pattern.scores == [Hint::Green; 5] {
            println!("\nCongratulations! You forced the AI into a corner.");
            println!("You won in {turn} turns");
            break;
        }

        turn += 1;
    }
}

fn calculate_pattern(guess: &str, secret: &str) -> Pattern {
    let guess_chars: Vec<char> = guess.chars().collect();
    let secret_chars: Vec<char> = secret.chars().collect();

    let mut result = [Hint::Gray; 5];
    let mut secret_used = [false; 5];
    let mut guess_used = [false; 5];

    for i in 0..5 {
        if guess_chars[i] == secret_chars[i] {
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
            if !secret_used[j] && guess_chars[i] == secret_chars[j] {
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
