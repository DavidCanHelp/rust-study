// ============================================================================
// String Manipulation Interview Questions
// ============================================================================
// This module contains common string-based interview questions.
// Strings are often tricky due to encoding, borrowing, and mutation.

use crate::questions::Question;

/// Returns all string manipulation questions
pub fn get_questions() -> Vec<Question> {
    vec![
        Question::new(
            "Anagram Check",
            "Determine if two strings are anagrams",
            run_anagram,
        ),
        Question::new(
            "Longest Substring",
            "Find longest substring without repeating chars",
            run_longest_substring,
        ),
        Question::new(
            "Longest Common Prefix",
            "Find common prefix in array of strings",
            run_longest_common_prefix,
        ),
        Question::new(
            "String Permutations",
            "Generate all permutations of a string",
            run_permutations,
        ),
        Question::new(
            "Group Anagrams",
            "Group strings that are anagrams",
            run_group_anagrams,
        ),
    ]
}

// ============================================================================
// ANAGRAM CHECK
// ============================================================================
// PROBLEM: Determine if two strings are anagrams
// Anagrams use the same characters but in different order
// Example: "listen" and "silent" are anagrams
//
// HOW TO SOLVE FROM SCRATCH:
// Approach 1: Sort both strings and compare - O(n log n)
// Approach 2: Count character frequencies - O(n)
//
// RUST CONCEPTS:
// - HashMap: For counting character occurrences
// - Char iteration: Working with Unicode characters
// - String comparison

fn run_anagram() -> String {
    let mut output = String::from("Anagram Checker:\n\n");

    let test_cases = vec![
        ("listen", "silent"),
        ("hello", "world"),
        ("anagram", "nagaram"),
        ("rat", "car"),
        ("evil", "vile"),
    ];

    for (s1, s2) in test_cases {
        let is_anagram = check_anagram(s1, s2);
        output.push_str(&format!(
            "\"{}\" and \"{}\"\n  → {}\n\n",
            s1,
            s2,
            if is_anagram { "✓ Anagrams" } else { "✗ Not anagrams" }
        ));
    }

    output.push_str("Approach: Count character frequencies using HashMap\n");
    output.push_str("Time Complexity: O(n)\nSpace Complexity: O(k) where k = unique chars");

    output
}

/// Checks if two strings are anagrams
///
/// STEP-BY-STEP:
/// 1. First check if lengths are different (can't be anagrams)
/// 2. Count frequency of each character in first string
/// 3. Decrease frequency for each character in second string
/// 4. If all frequencies end at 0, they're anagrams
fn check_anagram(s1: &str, s2: &str) -> bool {
    use std::collections::HashMap;

    // Different lengths = can't be anagrams
    if s1.len() != s2.len() {
        return false;
    }

    // Count character frequencies
    let mut char_count = HashMap::new();

    // Add counts for first string
    for ch in s1.chars() {
        *char_count.entry(ch).or_insert(0) += 1;
    }

    // Subtract counts for second string
    for ch in s2.chars() {
        let count = char_count.entry(ch).or_insert(0);
        *count -= 1;
        if *count < 0 {
            return false; // More of this char in s2 than s1
        }
    }

    // All counts should be 0
    char_count.values().all(|&count| count == 0)
}

// ============================================================================
// LONGEST SUBSTRING WITHOUT REPEATING CHARACTERS
// ============================================================================
// PROBLEM: Find the length of the longest substring without repeating chars
// Example: "abcabcbb" → "abc" (length 3)
//          "bbbbb" → "b" (length 1)
//          "pwwkew" → "wke" (length 3)
//
// HOW TO SOLVE FROM SCRATCH:
// Use the "sliding window" technique:
// 1. Use two pointers (left and right) to represent the window
// 2. Expand right pointer to include new characters
// 3. If we see a duplicate, shrink from left until no duplicates
// 4. Track the maximum window size seen
//
// RUST CONCEPTS:
// - HashMap: Track last seen position of each character
// - Char iteration with indices
// - Max tracking

fn run_longest_substring() -> String {
    let mut output = String::from("Longest Substring Without Repeating Characters:\n\n");

    let test_cases = vec!["abcabcbb", "bbbbb", "pwwkew", "dvdf", "tmmzuxt"];

    for test in test_cases {
        let (length, substring) = longest_substring_no_repeat(test);
        output.push_str(&format!(
            "\"{}\"\n  → Length: {}, Example: \"{}\"\n\n",
            test, length, substring
        ));
    }

    output.push_str("Approach: Sliding window with HashMap\n");
    output.push_str("Time Complexity: O(n)\nSpace Complexity: O(min(n, k)) where k = charset size");

    output
}

/// Finds the longest substring without repeating characters
///
/// STEP-BY-STEP:
/// 1. Keep a HashMap of character -> last seen index
/// 2. Use two pointers: left (start of window) and i (current position)
/// 3. For each character:
///    - If we've seen it, move left past its last occurrence
///    - Update the character's last seen index
///    - Track maximum window size
fn longest_substring_no_repeat(s: &str) -> (usize, String) {
    use std::collections::HashMap;

    let chars: Vec<char> = s.chars().collect();
    let mut last_seen: HashMap<char, usize> = HashMap::new();
    let mut left = 0; // Left boundary of current window
    let mut max_length = 0;
    let mut max_start = 0; // Starting position of longest substring

    for (i, &ch) in chars.iter().enumerate() {
        // If we've seen this character and it's in our current window
        if let Some(&last_pos) = last_seen.get(&ch) {
            if last_pos >= left {
                // Move left pointer past the duplicate
                left = last_pos + 1;
            }
        }

        // Update this character's last seen position
        last_seen.insert(ch, i);

        // Check if current window is the longest so far
        let current_length = i - left + 1;
        if current_length > max_length {
            max_length = current_length;
            max_start = left;
        }
    }

    // Extract the longest substring found
    let longest: String = chars[max_start..max_start + max_length].iter().collect();

    (max_length, longest)
}

// ============================================================================
// LONGEST COMMON PREFIX
// ============================================================================
// PROBLEM: Find the longest common prefix string amongst an array of strings
// Example: ["flower", "flow", "flight"] → "fl"
//          ["dog", "racecar", "car"] → ""
//
// HOW TO SOLVE FROM SCRATCH:
// Approach 1: Compare characters column by column
// Approach 2: Sort and compare first and last strings
//
// RUST CONCEPTS:
// - String slicing: &str[..n]
// - Character comparison across multiple strings
// - Early termination

fn run_longest_common_prefix() -> String {
    let mut output = String::from("Longest Common Prefix:\n\n");

    let test_cases: Vec<Vec<&str>> = vec![
        vec!["flower", "flow", "flight"],
        vec!["dog", "racecar", "car"],
        vec!["interspecies", "interstellar", "interstate"],
        vec!["prefix", "preflight", "preschool"],
    ];

    for test in test_cases {
        let prefix = longest_common_prefix(&test);
        output.push_str(&format!(
            "{:?}\n  → Prefix: \"{}\"\n\n",
            test,
            if prefix.is_empty() { "(none)" } else { &prefix }
        ));
    }

    output.push_str("Approach: Compare characters column by column\n");
    output.push_str("Time Complexity: O(S) where S = sum of all characters\n");
    output.push_str("Space Complexity: O(1)");

    output
}

/// Finds the longest common prefix among strings
///
/// STEP-BY-STEP:
/// 1. Handle edge cases (empty array)
/// 2. For each character position:
///    a. Get the character from the first string
///    b. Check if all other strings have the same character at that position
///    c. If yes, add to prefix; if no, we're done
fn longest_common_prefix(strs: &[&str]) -> String {
    if strs.is_empty() {
        return String::new();
    }

    // Use the first string as reference
    let first = strs[0];
    let mut prefix = String::new();

    // Check each character position
    for (i, ch) in first.chars().enumerate() {
        // Check if all other strings have this character at position i
        for s in strs.iter().skip(1) {
            // Check if string is too short or has different character
            if i >= s.len() || s.chars().nth(i) != Some(ch) {
                return prefix; // Found the end of common prefix
            }
        }

        // All strings have this character, add it to prefix
        prefix.push(ch);
    }

    prefix
}

// ============================================================================
// STRING PERMUTATIONS
// ============================================================================
// PROBLEM: Generate all permutations of a string
// Example: "abc" → ["abc", "acb", "bac", "bca", "cab", "cba"]
//
// HOW TO SOLVE FROM SCRATCH:
// Use backtracking:
// 1. For each position, try each available character
// 2. Recursively generate permutations for remaining characters
// 3. Backtrack and try next character
//
// RUST CONCEPTS:
// - Recursion with backtracking
// - Mutable string manipulation
// - Vector of strings

fn run_permutations() -> String {
    let mut output = String::from("String Permutations (Backtracking):\n\n");

    let test_cases = vec!["abc", "ab", "rust"];

    for test in test_cases {
        let perms = generate_permutations(test);
        output.push_str(&format!("\"{}\"\n", test));
        output.push_str(&format!("  → {} permutations: {:?}\n\n", perms.len(), perms));
    }

    output.push_str("Approach: Recursive backtracking\n");
    output.push_str("Time Complexity: O(n! × n)\n");
    output.push_str("Space Complexity: O(n! × n) for storing results");

    output
}

/// Generates all permutations of a string
fn generate_permutations(s: &str) -> Vec<String> {
    let mut chars: Vec<char> = s.chars().collect();
    let mut result = Vec::new();
    permute(&mut chars, 0, &mut result);
    result
}

/// Recursive helper for generating permutations
///
/// STEP-BY-STEP:
/// 1. Base case: if we've fixed all positions, add this permutation
/// 2. For each remaining position:
///    a. Swap it with the current position
///    b. Recursively generate permutations for rest
///    c. Swap back (backtrack)
fn permute(chars: &mut Vec<char>, start: usize, result: &mut Vec<String>) {
    // Base case: we've fixed all positions
    if start == chars.len() {
        result.push(chars.iter().collect());
        return;
    }

    // Try each character in the remaining positions
    for i in start..chars.len() {
        // Swap current position with position i
        chars.swap(start, i);

        // Recursively generate permutations for rest
        permute(chars, start + 1, result);

        // Backtrack: undo the swap
        chars.swap(start, i);
    }
}

// ============================================================================
// GROUP ANAGRAMS
// ============================================================================
// PROBLEM: Group strings that are anagrams of each other
// Example: ["eat", "tea", "tan", "ate", "nat", "bat"]
//       → [["eat", "tea", "ate"], ["tan", "nat"], ["bat"]]
//
// HOW TO SOLVE FROM SCRATCH:
// 1. For each string, create a "signature" (sorted characters)
// 2. Use the signature as a HashMap key
// 3. Group strings with the same signature
//
// RUST CONCEPTS:
// - HashMap<String, Vec<String>>
// - Sorting characters
// - Grouping data

fn run_group_anagrams() -> String {
    let mut output = String::from("Group Anagrams:\n\n");

    let words = vec!["eat", "tea", "tan", "ate", "nat", "bat"];
    output.push_str(&format!("Input: {:?}\n\n", words));

    let groups = group_anagrams(&words);
    output.push_str("Grouped anagrams:\n");
    for (i, group) in groups.iter().enumerate() {
        output.push_str(&format!("  Group {}: {:?}\n", i + 1, group));
    }

    output.push_str("\nApproach: Use sorted string as HashMap key\n");
    output.push_str("Time Complexity: O(n × k log k) where n = number of strings, k = max length\n");
    output.push_str("Space Complexity: O(n × k)");

    output
}

/// Groups strings that are anagrams
///
/// STEP-BY-STEP:
/// 1. Create a HashMap: sorted_string -> list of original strings
/// 2. For each string:
///    a. Sort its characters to create a signature
///    b. Add the original string to the group with that signature
/// 3. Return all groups
fn group_anagrams(strs: &[&str]) -> Vec<Vec<String>> {
    use std::collections::HashMap;

    let mut groups: HashMap<String, Vec<String>> = HashMap::new();

    for &s in strs {
        // Create signature: sort the characters
        let mut chars: Vec<char> = s.chars().collect();
        chars.sort_unstable();
        let signature: String = chars.iter().collect();

        // Add this string to the group with this signature
        groups.entry(signature).or_insert_with(Vec::new).push(s.to_string());
    }

    // Return all groups (discard the keys)
    groups.into_values().collect()
}
