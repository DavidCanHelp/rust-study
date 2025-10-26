// ============================================================================
// Application State Module
// ============================================================================
// This module defines the core state of our TUI application.
//
// KEY CONCEPTS FOR BEGINNERS:
// - State management: We keep track of what the user is doing (viewing menu, viewing results)
// - Enums: Used to represent a fixed set of options (like Menu or Results view)
// - Structs: Used to group related data together (like our App state)
// - Methods: Functions associated with a struct (impl App { ... })

use crate::questions::Question;

/// Represents which screen/view the user is currently seeing
///
/// WHY USE AN ENUM?
/// Enums are perfect when you have a fixed set of mutually exclusive options.
/// The app can EITHER show the menu OR show results - never both at once.
#[derive(Debug, Clone, PartialEq)]
pub enum AppView {
    /// The main menu showing all available questions
    Menu,
    /// The results view showing output from a selected question
    Results,
}

/// The main application state
///
/// This struct holds all the data our application needs to remember:
/// - What view we're on (menu or results)
/// - Which menu item is selected
/// - What questions are available
/// - What results to display
pub struct App {
    /// Current view (Menu or Results)
    pub current_view: AppView,

    /// Index of the currently selected menu item (0-based)
    /// For example, if the user is highlighting the 3rd question, this would be 2
    pub selected_index: usize,

    /// List of all available interview questions
    /// Each Question has a name, description, and function to run
    pub questions: Vec<Question>,

    /// Text to display in the results view
    /// This is populated when a question is executed
    pub results_text: String,

    /// Whether the user wants to quit the application
    pub should_quit: bool,
}

impl App {
    /// Creates a new App instance with all questions loaded
    ///
    /// HOW TO WRITE THIS FROM SCRATCH:
    /// 1. Decide what initial state makes sense (start at Menu view, first item selected)
    /// 2. Load all questions from our questions module
    /// 3. Initialize results as empty (no question run yet)
    /// 4. Set should_quit to false (we're just starting!)
    pub fn new() -> Self {
        Self {
            current_view: AppView::Menu,
            selected_index: 0,
            questions: crate::questions::get_all_questions(),
            results_text: String::new(),
            should_quit: false,
        }
    }

    /// Moves the selection down to the next question
    ///
    /// IMPORTANT RUST CONCEPT: Immutable by default
    /// Notice we use &mut self - this means we're borrowing the App mutably
    /// (we need to change it). Without 'mut', we couldn't modify selected_index.
    pub fn select_next(&mut self) {
        // Only allow moving down if we're not at the last item
        // questions.len() - 1 gives us the index of the last item
        if self.selected_index < self.questions.len().saturating_sub(1) {
            self.selected_index += 1;
        }
    }

    /// Moves the selection up to the previous question
    pub fn select_previous(&mut self) {
        // saturating_sub prevents underflow (going below 0)
        // Regular subtraction would panic if selected_index is 0
        self.selected_index = self.selected_index.saturating_sub(1);
    }

    /// Runs the currently selected question and switches to Results view
    ///
    /// HOW THIS WORKS:
    /// 1. Get the selected question from our list
    /// 2. Call its run() function to execute the code
    /// 3. Store the results
    /// 4. Switch to Results view so the user can see the output
    pub fn run_selected_question(&mut self) {
        if let Some(question) = self.questions.get(self.selected_index) {
            // Call the question's run function and store the output
            self.results_text = (question.run_fn)();

            // Switch to results view
            self.current_view = AppView::Results;
        }
    }

    /// Returns to the menu view from results
    pub fn back_to_menu(&mut self) {
        self.current_view = AppView::Menu;
    }

    /// Marks the app for shutdown
    pub fn quit(&mut self) {
        self.should_quit = true;
    }
}
