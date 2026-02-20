use std::collections::HashMap;

fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn word_count(text: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn is_palindrome(s: &str) -> bool {
    let chars: Vec<char> = s.chars().collect();
    let len = chars.len();
    for i in 0..len / 2 {
        if chars[i] != chars[len - 1 - i] {
            return false;
        }
    }
    true
}

fn main() {
    println!("Fibonacci sequence:");
    for i in 0..10 {
        print!("{}", fibonacci(i));
        if i < 9 {
            print!(", ");
        }
    }
    println!();

    let text = "hello world hello rust world rust rust";
    let counts = word_count(text);
    println!("\nWord counts for: \"{}\"", text);
    let mut pairs: Vec<_> = counts.iter().collect();
    pairs.sort_by_key(|(word, _)| *word);
    for (word, count) in pairs {
        println!("  {}: {}", word, count);
    }

    let words = ["racecar", "hello", "level", "world", "deified"];
    println!("\nPalindrome check:");
    for word in &words {
        println!("  {} -> {}", word, is_palindrome(word));
    }
}
