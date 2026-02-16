pub mod app;
pub mod build_runner;
pub mod chat;
pub mod progress;
pub mod tree_view;

use anyhow::Result;
use crossterm::{
    event::{self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEventKind},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    ExecutableCommand,
};
use ratatui::prelude::*;
use std::io::stdout;

use app::{App, AppMode};

pub async fn run() -> Result<()> {
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    stdout().execute(EnableBracketedPaste)?;
    let backend = CrosstermBackend::new(stdout());
    let mut terminal = Terminal::new(backend)?;

    let features_dir = std::env::current_dir()?.join("features");
    let mut app = App::new(&features_dir);

    loop {
        // Poll for finished responses from the background claude task
        let was_waiting = app.chat.is_waiting();
        app.chat.poll_response();
        if was_waiting && !app.chat.is_waiting() {
            // Response just finished — refresh the tree in case the agent changed it
            app.reload_tree();
        }

        // Poll for finished builds
        app.poll_build();

        terminal.draw(|frame| {
            app.render(frame);
        })?;

        if event::poll(std::time::Duration::from_millis(50))? {
            let event = event::read()?;

            // Handle paste events (bracketed paste)
            if let Event::Paste(text) = &event {
                if app.mode == AppMode::Chat && !app.chat.is_waiting() {
                    app.chat.input.push_str(text);
                }
                continue;
            }

            if let Event::Key(key) = event {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                // In CHAT mode, most keys go to the input box
                if app.mode == AppMode::Chat {
                    match key.code {
                        KeyCode::Esc => app.toggle_mode(),
                        KeyCode::Enter => {
                            let working_dir = std::env::current_dir().unwrap_or_default();
                            app.chat.send_message(&working_dir);
                        }
                        KeyCode::Backspace => {
                            app.chat.input.pop();
                        }
                        KeyCode::Up => {
                            app.chat.scroll_up(1);
                        }
                        KeyCode::Down => {
                            app.chat.scroll_down(1);
                        }
                        KeyCode::PageUp => {
                            app.chat.scroll_up(10);
                        }
                        KeyCode::PageDown => {
                            app.chat.scroll_down(10);
                        }
                        KeyCode::End => {
                            app.chat.scroll_to_bottom();
                        }
                        KeyCode::Char(c) => {
                            if !app.chat.is_waiting() {
                                app.chat.input.push(c);
                            }
                        }
                        _ => {}
                    }
                    continue;
                }

                // BUILD / RUN mode keys
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Tab => app.toggle_mode(),
                    KeyCode::Up | KeyCode::Char('k') => app.move_up(),
                    KeyCode::Down | KeyCode::Char('j') => app.move_down(),
                    KeyCode::Enter | KeyCode::Right => app.select_node(),
                    KeyCode::Char('a') => app.add_feature(),
                    KeyCode::Char('b') => app.start_build_selected(),
                    KeyCode::Char('c') => app.mode = AppMode::Chat,
                    KeyCode::Char('l') => {
                        // Toggle build log view (only in BUILD mode)
                        if app.mode == AppMode::Build && app.builds.has_logs() {
                            app.viewing_builds = !app.viewing_builds;
                        }
                    }
                    KeyCode::Esc => {
                        // Back to tree view from build logs
                        if app.viewing_builds {
                            app.viewing_builds = false;
                        }
                    }
                    KeyCode::Char('r') => {
                        if app.mode == AppMode::Run {
                            app.start_run().await;
                        } else {
                            app.reload_tree();
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    disable_raw_mode()?;
    stdout().execute(DisableBracketedPaste)?;
    stdout().execute(LeaveAlternateScreen)?;

    Ok(())
}
