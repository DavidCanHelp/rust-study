// ============================================================================
// Main Entry Point - TUI Event Loop
// ============================================================================
// This is the main file that sets up and runs the Terminal User Interface.
//
// KEY CONCEPTS FOR BEGINNERS:
// - Event loop: Continuously checking for user input and redrawing the screen
// - Terminal manipulation: Using crossterm to control the terminal
// - Error handling: Using Result<T, E> to handle things that can fail
// - RAII: Terminal cleanup happens automatically when variables go out of scope

mod app;
mod questions;
mod ui;

use app::{App, AppView};
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;

fn main() -> Result<(), io::Error> {
    // ========================================================================
    // STEP 1: Set up the terminal
    // ========================================================================
    // HOW TERMINAL SETUP WORKS:
    // 1. enable_raw_mode() - Lets us read keypresses immediately (not line-buffered)
    // 2. EnterAlternateScreen - Uses a separate screen buffer (doesn't mess up your shell)
    // 3. Create a CrosstermBackend - Bridges crossterm and ratatui
    // 4. Create a Terminal instance - This is what we'll draw to

    // Enable raw mode so we can read individual keypresses
    // Without this, we'd only get input after the user presses Enter
    enable_raw_mode()?;

    // Enter alternate screen - this creates a clean slate
    // When we exit, the terminal will restore what was there before
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    // Create the backend and terminal
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // ========================================================================
    // STEP 2: Create application state
    // ========================================================================
    let mut app = App::new();

    // ========================================================================
    // STEP 3: Run the main event loop
    // ========================================================================
    // This is the heart of the application!
    // We keep looping until the user quits
    let result = run_app(&mut terminal, &mut app);

    // ========================================================================
    // STEP 4: Clean up the terminal
    // ========================================================================
    // IMPORTANT: Always clean up, even if there was an error
    // This ensures the terminal is left in a good state

    // Disable raw mode
    disable_raw_mode()?;

    // Leave alternate screen (restore original terminal content)
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

    // Show the cursor again
    terminal.show_cursor()?;

    // If there was an error in the app loop, propagate it
    result
}

/// Runs the main application loop
///
/// HOW THE EVENT LOOP WORKS FROM SCRATCH:
/// 1. Draw the current state to the screen
/// 2. Wait for user input (keyboard event)
/// 3. Update the state based on the input
/// 4. Repeat until user wants to quit
///
/// This is the same pattern used in games and other interactive applications!
fn run_app<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> Result<(), io::Error> {
    // Keep looping until the user wants to quit
    loop {
        // ====================================================================
        // DRAW: Render the current state to the terminal
        // ====================================================================
        // The '?' operator is Rust's error handling shorthand
        // If terminal.draw returns an error, we return immediately with that error
        // Otherwise, we continue
        terminal.draw(|frame| {
            ui::render(frame, app);
        })?;

        // If the app is marked for shutdown, break out of the loop
        if app.should_quit {
            break;
        }

        // ====================================================================
        // INPUT: Wait for and handle keyboard events
        // ====================================================================
        // event::read() blocks until a key is pressed
        // This is efficient - we're not constantly polling
        if let Event::Key(key) = event::read()? {
            // Only handle KeyPress events (ignore KeyRelease and KeyRepeat)
            // This prevents double-triggering on some systems
            if key.kind == KeyEventKind::Press {
                handle_key_event(app, key);
            }
        }
    }

    Ok(())
}

/// Handles a single keyboard event and updates app state
///
/// HOW TO BUILD A KEY HANDLER FROM SCRATCH:
/// 1. Decide what keys should do what
/// 2. Use match to pattern match on the key code
/// 3. Call appropriate methods on the app state
/// 4. Handle different keys based on current view (menu vs results)
fn handle_key_event(app: &mut App, key: KeyEvent) {
    // 'Q' always quits, regardless of what view we're on
    if key.code == KeyCode::Char('q') || key.code == KeyCode::Char('Q') {
        app.quit();
        return;
    }

    // Handle keys differently based on current view
    match app.current_view {
        AppView::Menu => handle_menu_keys(app, key),
        AppView::Results => handle_results_keys(app, key),
    }
}

/// Handles keyboard input when viewing the menu
///
/// KEYS IN MENU VIEW:
/// - Up Arrow: Select previous question
/// - Down Arrow: Select next question
/// - Enter: Run the selected question
/// - Q: Quit
fn handle_menu_keys(app: &mut App, key: KeyEvent) {
    match key.code {
        // Arrow keys for navigation
        KeyCode::Up => app.select_previous(),
        KeyCode::Down => app.select_next(),

        // Enter to run the selected question
        KeyCode::Enter => app.run_selected_question(),

        // Ignore other keys
        _ => {}
    }
}

/// Handles keyboard input when viewing results
///
/// KEYS IN RESULTS VIEW:
/// - ESC or B: Go back to menu
/// - Q: Quit
fn handle_results_keys(app: &mut App, key: KeyEvent) {
    match key.code {
        // ESC or 'B' to go back to menu
        KeyCode::Esc | KeyCode::Char('b') | KeyCode::Char('B') => app.back_to_menu(),

        // Ignore other keys (Q is handled globally)
        _ => {}
    }
}
