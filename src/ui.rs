// ============================================================================
// UI Rendering Module
// ============================================================================
// This module handles all the visual presentation using the ratatui library.
//
// KEY CONCEPTS FOR BEGINNERS:
// - TUI (Terminal User Interface): A graphical interface in the terminal
// - Widgets: Building blocks for the UI (like List, Block, Paragraph)
// - Layout: How to divide the screen into sections
// - Rendering: Drawing the UI to the terminal

use crate::app::{App, AppView};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Frame,
};

/// Main render function - called every frame to draw the UI
///
/// HOW RENDERING WORKS:
/// 1. This function is called repeatedly in a loop (like a game engine)
/// 2. We look at the current state (app.current_view)
/// 3. We call the appropriate rendering function for that view
/// 4. ratatui handles actually drawing to the terminal
///
/// RUST CONCEPTS:
/// - Borrowing: &mut Frame borrows the frame mutably (we need to modify it)
/// - Pattern matching: 'match' is like a powerful switch statement
pub fn render(frame: &mut Frame, app: &App) {
    // Match on the current view and call the appropriate render function
    match app.current_view {
        AppView::Menu => render_menu(frame, app),
        AppView::Results => render_results(frame, app),
    }
}

/// Renders the main menu showing all available questions
///
/// HOW TO BUILD A TUI MENU FROM SCRATCH:
/// 1. Create a title/header
/// 2. Convert questions to list items
/// 3. Highlight the selected item
/// 4. Add instructions at the bottom
/// 5. Put it all in a bordered box (Block)
fn render_menu(frame: &mut Frame, app: &App) {
    // Get the size of the terminal
    let size = frame.area();

    // Create a vertical layout with 3 sections: title, menu, instructions
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),   // Title section (3 lines)
            Constraint::Min(0),      // Menu section (takes remaining space)
            Constraint::Length(3),   // Instructions section (3 lines)
        ])
        .split(size);

    // ========================================================================
    // TITLE SECTION
    // ========================================================================
    let title = Paragraph::new("Rust Interview Questions")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(title, chunks[0]);

    // ========================================================================
    // MENU SECTION
    // ========================================================================
    // Convert each question into a ListItem
    // This is a great example of Rust's iterator pattern!
    //
    // ITERATOR CHAIN EXPLANATION:
    // 1. .iter() - Create an iterator over questions
    // 2. .enumerate() - Add index numbers (0, 1, 2, ...)
    // 3. .map() - Transform each item into a ListItem
    // 4. .collect() - Gather all items into a Vec
    let items: Vec<ListItem> = app
        .questions
        .iter()
        .enumerate()
        .map(|(i, question)| {
            // Create the text for this menu item
            // Format: "1. FizzBuzz - Classic programming challenge"
            let content = format!("{}. {} - {}", i + 1, question.name, question.description);

            // Wrap the text in a Line (ratatui's text type)
            let line = Line::from(content);

            // Create a ListItem from the line
            ListItem::new(line)
        })
        .collect();

    // Create the List widget with all our items
    let list = List::new(items)
        .block(
            Block::default()
                .title("Select a Question (↑/↓ to navigate, Enter to run, Q to quit)")
                .borders(Borders::ALL),
        )
        // Highlight style for the selected item
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> "); // Symbol shown next to selected item

    // Render the list with the current selection
    // We use StatefulWidget because the list needs to track which item is selected
    frame.render_stateful_widget(
        list,
        chunks[1],
        &mut ratatui::widgets::ListState::default().with_selected(Some(app.selected_index)),
    );

    // ========================================================================
    // INSTRUCTIONS SECTION
    // ========================================================================
    let instructions = Paragraph::new(
        "Press Enter to run the selected question | Press Q to quit | ↑/↓ to navigate"
    )
    .style(Style::default().fg(Color::Gray))
    .alignment(Alignment::Center)
    .block(Block::default().borders(Borders::ALL));

    frame.render_widget(instructions, chunks[2]);
}

/// Renders the results view showing the output of a question
///
/// HOW TO BUILD A RESULTS VIEW FROM SCRATCH:
/// 1. Create a title showing which question was run
/// 2. Display the results text (possibly long, with scrolling)
/// 3. Add a "back to menu" instruction
/// 4. Use Wrap to handle long lines
fn render_results(frame: &mut Frame, app: &App) {
    let size = frame.area();

    // Create a vertical layout: title, results, instructions
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),   // Title
            Constraint::Min(0),      // Results (takes most of the space)
            Constraint::Length(3),   // Instructions
        ])
        .split(size);

    // ========================================================================
    // TITLE SECTION
    // ========================================================================
    let question_name = app
        .questions
        .get(app.selected_index)
        .map(|q| q.name.as_str())
        .unwrap_or("Unknown");

    let title = Paragraph::new(format!("Results: {}", question_name))
        .style(Style::default().fg(Color::Green).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(title, chunks[0]);

    // ========================================================================
    // RESULTS SECTION
    // ========================================================================
    // Create a paragraph with the results text
    // Wrap::default() makes long lines wrap instead of being cut off
    let results = Paragraph::new(app.results_text.clone())
        .style(Style::default().fg(Color::White))
        .block(
            Block::default()
                .title("Output")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Green)),
        )
        .wrap(Wrap { trim: false }); // Don't trim whitespace (preserve formatting)

    frame.render_widget(results, chunks[1]);

    // ========================================================================
    // INSTRUCTIONS SECTION
    // ========================================================================
    let instructions = Paragraph::new("Press ESC or B to go back to menu | Press Q to quit")
        .style(Style::default().fg(Color::Gray))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));

    frame.render_widget(instructions, chunks[2]);
}
