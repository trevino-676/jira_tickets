use crate::models::AppState;
use crate::ui;
use crate::{app::App, models::CurrentEditing};
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::Terminal;
use std::error::Error;

pub fn run<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
) -> Result<(), Box<dyn Error>> {
    loop {
        terminal.draw(|f| ui::render(f, app))?;

        if let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            match app.app_state {
                AppState::Normal => match key.code {
                    KeyCode::Char('q') => return Ok(()),
                    KeyCode::Char('i') | KeyCode::Char('a') => {
                        app.enter_edit_mode();
                    }
                    KeyCode::Char('j') | KeyCode::Down => {
                        app.next();
                    }
                    KeyCode::Char('k') | KeyCode::Up => {
                        app.previous();
                    }
                    KeyCode::Char('u') => {
                        app.enter_status_mode();
                    }
                    KeyCode::Char('+') => {
                        app.increase_story_points()?;
                        app.refresh_task()?;
                    }
                    KeyCode::Char('-') => {
                        app.decrease_story_points()?;
                        app.refresh_task()?;
                    }
                    KeyCode::Char(' ') => {
                        app.enter_info_mode();
                    }
                    KeyCode::Char('f') => {
                        app.app_state = AppState::Filters;
                        app.current_editing = Some(CurrentEditing::FromDate);
                    }
                    KeyCode::Char('t') => {
                        app.app_state = AppState::Filters;
                        app.current_editing = Some(CurrentEditing::ToDate);
                    }
                    KeyCode::Esc => {
                        app.current_editing = None;
                    }
                    KeyCode::Char('D') => {
                        app.from = String::new();
                        app.to = String::new();
                    }
                    _ => {}
                },
                AppState::Editing => match key.code {
                    KeyCode::Esc => {
                        app.exit_edit_mode();
                    }
                    KeyCode::Char(c) => {
                        app.input_char(c);
                    }
                    KeyCode::Backspace => {
                        app.input_backspace();
                    }
                    KeyCode::Enter => {
                        app.add_task()?;
                        app.exit_edit_mode();
                        app.refresh_task()?;
                    }
                    _ => {}
                },
                AppState::SelectStatus => match key.code {
                    KeyCode::Esc => {
                        app.exit_status_mode();
                    }
                    KeyCode::Char('j') | KeyCode::Down => app.next_status(),
                    KeyCode::Char('k') | KeyCode::Up => app.previous_status(),
                    KeyCode::Enter => {
                        app.change_status()?;
                        app.exit_status_mode();
                        app.refresh_task()?;
                    }
                    _ => {}
                },
                AppState::Info => match key.code {
                    KeyCode::Esc => app.exit_info_mode(),
                    _ => {}
                },
                AppState::Filters => match key.code {
                    KeyCode::Char(c) => {
                        match &app.current_editing {
                            Some(x) => {
                                if x == &CurrentEditing::FromDate {
                                    app.from.push(c);
                                }
                                if x == &CurrentEditing::ToDate {
                                    app.to.push(c);
                                }
                            }
                            None => {}
                        };
                    }
                    KeyCode::Esc => {
                        app.app_state = AppState::Normal;
                        app.current_editing = None;
                    }
                    KeyCode::Backspace => {
                        match &app.current_editing {
                            Some(x) => {
                                if x == &CurrentEditing::FromDate {
                                    app.from.pop();
                                }
                                if x == &CurrentEditing::ToDate {
                                    app.to.pop();
                                }
                            }
                            None => {}
                        };
                    }
                    KeyCode::Tab => {
                        if app.current_editing.is_none() {
                            return Ok(());
                        }

                        if let Some(field) = app.current_editing.as_ref() {
                            match field {
                                CurrentEditing::FromDate => {
                                    app.current_editing = Some(CurrentEditing::ToDate)
                                }
                                CurrentEditing::ToDate => {
                                    app.current_editing = Some(CurrentEditing::FromDate)
                                }
                            }
                        }
                    }
                    KeyCode::Enter => {
                        if app.from.is_empty() || app.to.is_empty() {
                            // Todo: Show error messages
                            return Ok(());
                        }

                        app.filter_tasks()?;
                        app.current_editing = None;
                        app.app_state = AppState::Normal;
                    }
                    _ => {}
                },
            }
        }
    }
}
