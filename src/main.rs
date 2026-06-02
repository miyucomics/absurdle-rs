use std::collections::HashMap;
use std::io::{self, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Hint {
    Gray,
    Yellow,
    Green,
}

type Pattern = [Hint; 5];

fn main() {
    let original: Vec<String> = include_str!("words.txt").lines().collect();

    let mut turn = 1;
    loop {
        print!("\n[Turn {}] Enter a 5-letter guess: ", turn);
        io::stdout().flush().unwrap();

        let mut guess = String::new();
        io::stdin().read_line(&mut guess).unwrap();
        let guess = guess.trim().to_uppercase();

        if guess.len() != 5 {
            println!("Please enter a valid 5-letter word.");
            continue;
        }

        let mut buckets: HashMap<Pattern, Vec<String>> = HashMap::new();

        for secret_word in &possible_words {
            let pattern = calculate_pattern(&guess, secret_word);
            buckets
                .entry(pattern)
                .or_default()
                .push(secret_word.clone());
        }

        let (best_pattern, remaining_words) = buckets
            .into_iter()
            .max_by_key(|(_, words)| words.len())
            .unwrap();

        possible_words = remaining_words;
        print_pattern(&best_pattern);

        if best_pattern == [Hint::Green; 5] {
            println!("\nCongratulations! You forced the AI into a corner.");
            println!("You won in {} turns!", turn);
            break;
        }

        turn += 1;
    }
}

fn calculate_pattern(guess: &str, secret: &str) -> Pattern {
    let mut result = [Hint::Gray; 5];
    let guess_chars: Vec<char> = guess.chars().collect();
    let mut secret_chars: Vec<char> = secret.chars().collect();
    let mut secret_used = [false; 5];
    let mut guess_used = [false; 5];

    for i in 0..5 {
        if guess_chars[i] == secret_chars[i] {
            result[i] = Hint::Green;
            secret_used[i] = true;
            guess_used[i] = true;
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

    result
}

fn print_pattern(pattern: &Pattern) {
    for res in pattern {
        match res {
            Hint::Gray => print!("⬛"),
            Hint::Yellow => print!("🟨"),
            Hint::Green => print!("🟩"),
        }
    }
    println!();
}
