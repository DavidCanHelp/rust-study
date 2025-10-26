// ============================================================================
// Classic Interview Questions
// ============================================================================
// This module contains the most commonly asked interview questions.
// Each question includes extensive comments on how to solve it from scratch.

use crate::questions::Question;

/// Returns all classic interview questions
pub fn get_questions() -> Vec<Question> {
    vec![
        Question::new("FizzBuzz", "Classic divisibility problem", run_fizzbuzz),
        Question::new(
            "Fibonacci",
            "Generate Fibonacci sequence",
            run_fibonacci,
        ),
        Question::new("Palindrome", "Check if string is palindrome", run_palindrome),
        Question::new(
            "Two Sum",
            "Find two numbers that sum to target",
            run_two_sum,
        ),
        Question::new("Reverse String", "Reverse a string in-place", run_reverse_string),
    ]
}

// ============================================================================
// FIZZBUZZ
// ============================================================================
// PROBLEM: Print numbers from 1 to 100, but:
// - For multiples of 3, print "Fizz"
// - For multiples of 5, print "Buzz"
// - For multiples of both 3 and 5, print "FizzBuzz"
//
// HOW TO SOLVE FROM SCRATCH:
// 1. Loop through numbers 1 to 100
// 2. Check if divisible by both 3 and 5 first (order matters!)
// 3. Then check divisible by 3
// 4. Then check divisible by 5
// 5. Otherwise print the number
//
// RUST CONCEPTS:
// - Ranges: 1..=100 is an inclusive range (includes 100)
// - Modulo operator: % gives remainder of division
// - String building: format! macro for creating formatted strings
// - Conditionals: if/else if/else chain

fn run_fizzbuzz() -> String {
    let mut output = String::from("FizzBuzz (1-100):\n\n");

    // Loop from 1 to 100 (inclusive)
    // The ..= syntax means "inclusive range" (includes the end value)
    for i in 1..=100 {
        // Check divisibility by both 3 and 5 FIRST
        // This is important! If we checked 3 or 5 first, we'd miss FizzBuzz
        if i % 15 == 0 {
            // Divisible by both 3 and 5 (15 is LCM of 3 and 5)
            output.push_str("FizzBuzz\n");
        } else if i % 3 == 0 {
            // Divisible by 3 only
            output.push_str("Fizz\n");
        } else if i % 5 == 0 {
            // Divisible by 5 only
            output.push_str("Buzz\n");
        } else {
            // Not divisible by 3 or 5, print the number
            output.push_str(&format!("{}\n", i));
        }
    }

    output
}

// ============================================================================
// FIBONACCI SEQUENCE
// ============================================================================
// PROBLEM: Generate the first N numbers in the Fibonacci sequence
// The sequence is: 0, 1, 1, 2, 3, 5, 8, 13, 21, 34, ...
// Each number is the sum of the previous two
//
// HOW TO SOLVE FROM SCRATCH:
// 1. Start with the first two numbers: 0 and 1
// 2. Keep track of the previous two numbers
// 3. For each new number: add the previous two
// 4. Update the "previous two" variables
// 5. Repeat N times
//
// RUST CONCEPTS:
// - Mutable variables: let mut allows changing a variable
// - Tuple destructuring: (a, b) = (b, a+b) swaps and updates in one line
// - Vec: Dynamic array that can grow
// - Iteration: Simple for loop with a counter

fn run_fibonacci() -> String {
    let n = 20; // How many Fibonacci numbers to generate
    let mut output = format!("First {} Fibonacci numbers:\n\n", n);

    // Start with an empty vector to store our numbers
    let mut fib_numbers = Vec::new();

    // The first two Fibonacci numbers are 0 and 1
    let mut prev = 0u64; // u64 = 64-bit unsigned integer (can hold large numbers)
    let mut curr = 1u64;

    // Generate N fibonacci numbers
    for i in 0..n {
        // For the first two numbers, use our starting values
        if i == 0 {
            fib_numbers.push(prev);
        } else if i == 1 {
            fib_numbers.push(curr);
        } else {
            // Calculate the next number (sum of previous two)
            let next = prev + curr;
            fib_numbers.push(next);

            // Update prev and curr for the next iteration
            // This is the classic "sliding window" technique
            prev = curr;
            curr = next;
        }
    }

    // Format the output nicely
    for (i, num) in fib_numbers.iter().enumerate() {
        output.push_str(&format!("F({}) = {}\n", i, num));
    }

    output.push_str(&format!("\nTime Complexity: O(n)\nSpace Complexity: O(n)"));

    output
}

// ============================================================================
// PALINDROME CHECK
// ============================================================================
// PROBLEM: Check if a string reads the same forwards and backwards
// Examples: "racecar", "A man a plan a canal Panama" (ignoring case/spaces)
//
// HOW TO SOLVE FROM SCRATCH:
// Approach 1 (Simple): Reverse the string and compare
// Approach 2 (Optimal): Two pointers from start and end
//
// RUST CONCEPTS:
// - String methods: chars(), collect()
// - Iterators: rev() to reverse
// - Comparison: Case-insensitive comparison
// - Filter: Removing non-alphanumeric characters

fn run_palindrome() -> String {
    let mut output = String::from("Palindrome Checker:\n\n");

    let test_cases = vec![
        "racecar",
        "hello",
        "A man a plan a canal Panama",
        "Was it a car or a cat I saw",
        "hello world",
    ];

    for test in test_cases {
        let is_palindrome = check_palindrome(test);
        output.push_str(&format!(
            "\"{}\"\n  → {}\n\n",
            test,
            if is_palindrome { "✓ Palindrome" } else { "✗ Not a palindrome" }
        ));
    }

    output.push_str("Approach: Clean string → Compare with reverse\n");
    output.push_str("Time Complexity: O(n)\nSpace Complexity: O(n)");

    output
}

/// Helper function to check if a string is a palindrome
///
/// STEP-BY-STEP IMPLEMENTATION:
/// 1. Convert to lowercase (so 'A' and 'a' are treated the same)
/// 2. Keep only letters and numbers (remove spaces, punctuation)
/// 3. Reverse the cleaned string
/// 4. Compare: if they're equal, it's a palindrome!
fn check_palindrome(s: &str) -> bool {
    // Clean the string: lowercase, keep only alphanumeric
    let cleaned: String = s
        .chars() // Convert to iterator of characters
        .filter(|c| c.is_alphanumeric()) // Keep only letters and numbers
        .map(|c| c.to_lowercase().next().unwrap()) // Convert to lowercase
        .collect(); // Collect back into a String

    // Reverse the cleaned string
    let reversed: String = cleaned.chars().rev().collect();

    // A palindrome reads the same forwards and backwards
    cleaned == reversed
}

// ============================================================================
// TWO SUM
// ============================================================================
// PROBLEM: Given an array of integers and a target sum, find two numbers
// that add up to the target. Return their indices.
//
// HOW TO SOLVE FROM SCRATCH:
// Approach 1 (Brute Force): Check every pair - O(n²)
// Approach 2 (Optimal): Use a HashMap to track seen numbers - O(n)
//
// RUST CONCEPTS:
// - HashMap: Key-value storage for fast lookups
// - Option: Rust's way of representing "might have a value or might not"
// - Borrowing: &nums borrows the array without taking ownership
// - Pattern matching: if let Some(...) = ...

fn run_two_sum() -> String {
    let mut output = String::from("Two Sum Problem:\n\n");

    let nums = vec![2, 7, 11, 15, 3, 6];
    let target = 9;

    output.push_str(&format!("Array: {:?}\n", nums));
    output.push_str(&format!("Target: {}\n\n", target));

    match two_sum(&nums, target) {
        Some((i, j)) => {
            output.push_str(&format!(
                "Found: nums[{}] + nums[{}] = {} + {} = {}\n\n",
                i, j, nums[i], nums[j], target
            ));
        }
        None => {
            output.push_str("No solution found\n\n");
        }
    }

    output.push_str("Approach: HashMap to track seen numbers\n");
    output.push_str("Time Complexity: O(n)\nSpace Complexity: O(n)");

    output
}

/// Finds two indices where nums[i] + nums[j] = target
///
/// STEP-BY-STEP IMPLEMENTATION:
/// 1. Create a HashMap to remember numbers we've seen
/// 2. For each number, calculate what we need to reach the target
/// 3. Check if we've seen that "complement" number before
/// 4. If yes: we found our pair! Return the indices
/// 5. If no: remember this number and keep going
fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    use std::collections::HashMap;

    // HashMap to store: value -> index
    // This lets us quickly check "have we seen this number before?"
    let mut seen = HashMap::new();

    // Iterate through the array with indices
    for (i, &num) in nums.iter().enumerate() {
        // What number do we need to reach the target?
        let complement = target - num;

        // Have we seen this complement before?
        if let Some(&j) = seen.get(&complement) {
            // Yes! We found a pair: nums[j] + nums[i] = target
            return Some((j, i));
        }

        // Remember this number and its index for future iterations
        seen.insert(num, i);
    }

    // No solution found
    None
}

// ============================================================================
// REVERSE STRING
// ============================================================================
// PROBLEM: Reverse a string in place (or create a reversed copy)
//
// HOW TO SOLVE FROM SCRATCH:
// Approach 1: Collect characters in reverse order
// Approach 2: Two pointers (swap from ends toward middle)
//
// RUST CONCEPTS:
// - Strings vs &str: String is owned, &str is borrowed
// - UTF-8: Rust strings are UTF-8, can't index directly
// - Iterators: chars() gives us characters, rev() reverses
// - Collection: collect() builds a new String from characters

fn run_reverse_string() -> String {
    let mut output = String::from("Reverse String:\n\n");

    let test_cases = vec![
        "hello",
        "Rust",
        "A man a plan a canal Panama",
        "12345",
    ];

    for test in test_cases {
        let reversed = reverse_string(test);
        output.push_str(&format!("\"{}\" → \"{}\"\n", test, reversed));
    }

    output.push_str("\nApproach: Collect characters in reverse\n");
    output.push_str("Time Complexity: O(n)\nSpace Complexity: O(n)");

    output
}

/// Reverses a string by collecting characters in reverse order
///
/// STEP-BY-STEP IMPLEMENTATION:
/// 1. Convert string to an iterator of characters
/// 2. Reverse the iterator
/// 3. Collect back into a String
///
/// WHY THIS WORKS:
/// Rust strings are UTF-8, so we can't just reverse bytes.
/// We need to reverse at the character level to handle Unicode correctly.
fn reverse_string(s: &str) -> String {
    // chars() creates an iterator over Unicode characters
    // rev() reverses the iterator
    // collect() builds a new String from the reversed characters
    s.chars().rev().collect()
}
