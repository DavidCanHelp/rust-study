// ============================================================================
// Questions Module - Central Registry
// ============================================================================
// This module defines what a "Question" is and collects all questions
// from the various sub-modules.
//
// KEY CONCEPTS FOR BEGINNERS:
// - Module system: How Rust organizes code into separate files
// - Struct with function pointers: Storing a reference to a function
// - Public API: What other parts of the code can access (pub)

// ============================================================================
// SUB-MODULE DECLARATIONS
// ============================================================================
// These lines tell Rust that we have sub-modules in separate files
// The files are: classic.rs, data_structures.rs, algorithms.rs, strings.rs
pub mod algorithms;
pub mod classic;
pub mod data_structures;
pub mod strings;

// ============================================================================
// QUESTION STRUCT DEFINITION
// ============================================================================
/// Represents a single interview question with metadata and a run function
///
/// HOW THIS WORKS:
/// - name: Short name like "FizzBuzz"
/// - description: One-line description shown in the menu
/// - run_fn: A function pointer that runs the question and returns output
///
/// FUNCTION POINTERS IN RUST:
/// The type 'fn() -> String' means:
/// - fn: This is a function
/// - (): It takes no parameters
/// - -> String: It returns a String
///
/// This lets us store different functions in a Vec and call them dynamically!
pub struct Question {
    /// Short name of the question (e.g., "FizzBuzz")
    pub name: String,

    /// Brief description shown in the menu (e.g., "Classic programming challenge")
    pub description: String,

    /// Function to run that executes the question and returns formatted output
    /// When called, it should return a String containing the results
    pub run_fn: fn() -> String,
}

impl Question {
    /// Helper function to create a new Question
    ///
    /// HOW TO WRITE THIS FROM SCRATCH:
    /// 1. Accept the three pieces of information we need
    /// 2. Convert string slices (&str) to owned Strings
    /// 3. Return a Question struct with all fields filled in
    pub fn new(name: &str, description: &str, run_fn: fn() -> String) -> Self {
        Self {
            // .to_string() converts &str (borrowed) to String (owned)
            // This is necessary because the Question struct stores owned Strings
            name: name.to_string(),
            description: description.to_string(),
            run_fn,
        }
    }
}

// ============================================================================
// QUESTION COLLECTION
// ============================================================================
/// Collects all questions from all modules into a single Vec
///
/// HOW TO BUILD A QUESTION REGISTRY FROM SCRATCH:
/// 1. Create an empty Vec to hold questions
/// 2. Get questions from each module and add them to the Vec
/// 3. Return the complete list
///
/// This function is called once at app startup to build the menu.
pub fn get_all_questions() -> Vec<Question> {
    let mut questions = Vec::new();

    // Add classic questions (FizzBuzz, Fibonacci, etc.)
    questions.extend(classic::get_questions());

    // Add data structure questions (LinkedList, Trees, etc.)
    questions.extend(data_structures::get_questions());

    // Add algorithm questions (Binary Search, Sorting, etc.)
    questions.extend(algorithms::get_questions());

    // Add string manipulation questions
    questions.extend(strings::get_questions());

    questions
}
