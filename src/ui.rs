use crate::app::App;
use crate::models::{AppState, CurrentEditing};
use ratatui::layout::Rect;
use ratatui::style::Stylize;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, List};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Paragraph, Row, Table},
};

pub fn render(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(3),
        ])
        .split(f.area());

    render_title(f, app, chunks[0]);
    render_table(f, app, chunks[1]);
    render_pagination_info(f, app, chunks[2]);
    render_popup_form(f, app, chunks[1]);
    render_edit_help(f, app, chunks[2]);
    render_popup_status_list(f, app, chunks[1]);
    render_info_section(f, app, chunks[1]);
}

fn render_title(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    match app.app_state {
        AppState::Normal | AppState::Filters => {
            let chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
                .split(area);
            let title = Paragraph::new("iSeq2 tasks list")
                .style(
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                )
                .block(Block::default().borders(Borders::ALL));
            f.render_widget(title, chunks[0]);
            render_filters(f, app, chunks[1]);
        }
        AppState::Editing => {
            let title = Paragraph::new("Store new task")
                .style(
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                )
                .block(Block::default().borders(Borders::ALL));
            f.render_widget(title, area);
        }
        AppState::SelectStatus => {
            let title = Paragraph::new("Update task status")
                .style(
                    Style::default()
                        .fg(Color::LightBlue)
                        .add_modifier(Modifier::BOLD),
                )
                .block(Block::default().borders(Borders::ALL));
            f.render_widget(title, area);
        }
        AppState::Info => {
            let i = match app.table_state.selected() {
                Some(i) => i,
                None => 0,
            };
            let title = Paragraph::new(format!("Task: {}", app.tasks[i].name))
                .style(
                    Style::default()
                        .fg(Color::LightBlue)
                        .add_modifier(Modifier::BOLD),
                )
                .block(Block::default().borders(Borders::ALL));
            f.render_widget(title, area);
        }
    }
}

fn render_table(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    let header = Row::new(["Id", "Name", "Status", "Story Points"])
        .style(Style::new().bold())
        .bottom_margin(1);

    let rows: Vec<Row> = app
        .tasks
        .iter()
        .map(|task| {
            Row::new([
                task.id.to_string(),
                task.name.clone(),
                task.status.clone(),
                task.story_points.to_string(),
            ])
        })
        .collect();

    let widths = [
        Constraint::Percentage(25),
        Constraint::Percentage(25),
        Constraint::Percentage(25),
        Constraint::Percentage(25),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .column_spacing(1)
        .style(Color::Cyan)
        .block(Block::default().borders(Borders::ALL))
        .row_highlight_style(Style::new().on_black().bold())
        .column_highlight_style(Color::Gray)
        .cell_highlight_style(Style::new().reversed().yellow())
        .highlight_symbol("> ");

    f.render_stateful_widget(table, area, &mut app.table_state);
}

fn render_pagination_info(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    let pagination_info = app.pagination_info();
    let pagination = Paragraph::new(pagination_info)
        .style(Style::default().fg(Color::Cyan))
        .block(Block::default().borders(Borders::ALL).title("Paginaiton"));
    f.render_widget(pagination, area);
}

fn render_popup_form(f: &mut Frame, app: &mut App, area: ratatui::layout::Rect) {
    if app.app_state == AppState::Editing {
        f.render_widget(Clear, area);
        let c_area = centered_rect(60, 25, area);
        let input = Paragraph::new(app.name_input.to_string())
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default().borders(Borders::ALL).title("Task name"));

        f.render_widget(input, c_area);
    }
}

fn render_popup_status_list(f: &mut Frame, app: &mut App, area: Rect) {
    if app.app_state == AppState::SelectStatus {
        f.render_widget(Clear, area);
        let list = List::new(app.status_list)
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default().borders(Borders::ALL).title("Task status"))
            .highlight_symbol("> ");
        let ceter_area = centered_rect(60, 25, area);
        f.render_stateful_widget(list, ceter_area, &mut app.list_status_state);
    }
}

fn render_edit_help(f: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    if app.app_state == AppState::Editing || app.app_state == AppState::SelectStatus {
        f.render_widget(Clear, area);
        let msg = vec![
            Span::styled("Enter", Style::default().fg(Color::Green)),
            Span::raw(" save | "),
            Span::styled("Esc", Style::default().fg(Color::Red)),
            Span::raw(" cancel"),
        ];

        let help = Paragraph::new(Line::from(msg))
            .style(Style::default())
            .block(Block::default().borders(Borders::ALL).title("Controls"));
        f.render_widget(help, area);
    }
}

fn render_info_section(f: &mut Frame, app: &mut App, area: Rect) {
    if app.app_state != AppState::Info {
        return;
    }
    f.render_widget(Clear, area);

    let outer_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(vec![Constraint::Percentage(20), Constraint::Percentage(80)])
        .split(area);

    let info_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![
            Constraint::Percentage(10),
            Constraint::Percentage(13),
            Constraint::Percentage(13),
            Constraint::Percentage(13),
            Constraint::Percentage(13),
            Constraint::Fill(1),
        ])
        .split(outer_layout[0]);

    let i = match app.table_state.selected() {
        Some(i) => i,
        None => 0,
    };

    let name = Paragraph::new(app.tasks[i].name.as_str())
        .style(Style::default().fg(Color::White))
        .block(Block::default().borders(Borders::ALL).title("Name"));
    f.render_widget(name, info_layout[0]);

    let status = Paragraph::new(app.tasks[i].status.as_str())
        .style(Style::default().fg(Color::White))
        .block(Block::default().borders(Borders::ALL).title("Status"));
    f.render_widget(status, info_layout[1]);

    let story_points = Paragraph::new(app.tasks[i].story_points.to_string())
        .style(Style::default().fg(Color::White))
        .block(Block::default().borders(Borders::ALL).title("Story points"));
    f.render_widget(story_points, info_layout[2]);

    let created_date = Paragraph::new(app.tasks[i].start_date.as_str())
        .style(Style::default().fg(Color::White))
        .block(Block::default().borders(Borders::ALL).title("Created at"));
    f.render_widget(created_date, info_layout[3]);

    let updated = Paragraph::new(app.tasks[i].update_date.as_str())
        .style(Style::default().fg(Color::White))
        .block(Block::default().borders(Borders::ALL).title("Last update"));
    f.render_widget(updated, info_layout[4]);

    let end = Paragraph::new(app.tasks[i].end_date.as_str())
        .style(Style::default().fg(Color::White))
        .block(Block::default().borders(Borders::ALL).title("Finished"));
    f.render_widget(end, info_layout[5]);

    let _ = app.get_task_info(app.tasks[i].id);

    let mut items: Vec<String> = vec![];
    for item in app.task_info.iter() {
        items.push(format!(
            "{} -> {}, {}",
            item.prev_status, item.next_status, item.create_date
        ));
    }
    let list = List::new(items)
        .style(Style::default().fg(Color::White))
        .block(Block::default().borders(Borders::ALL).title("History"));
    f.render_widget(list, outer_layout[1]);
}

fn centered_rect(
    percent_x: u16,
    percent_y: u16,
    area: ratatui::layout::Rect,
) -> ratatui::layout::Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn render_filters(f: &mut Frame, app: &mut App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    if app.app_state != AppState::Normal && app.app_state != AppState::Filters {
        return;
    }

    let active_style = Style::default().fg(Color::LightYellow);
    let mut from_block = Block::default().title("From").borders(Borders::ALL);
    let mut to_block = Block::default().title("To").borders(Borders::ALL);

    if let Some(editing) = &app.current_editing {
        match editing {
            CurrentEditing::FromDate => from_block = from_block.style(active_style),
            CurrentEditing::ToDate => to_block = to_block.style(active_style),
        };
    }

    let from_text = Paragraph::new(app.from.clone())
        .block(from_block)
        .style(Style::default().fg(Color::Cyan));
    f.render_widget(from_text, chunks[0]);

    let to_text = Paragraph::new(app.to.clone())
        .block(to_block)
        .style(Style::default().fg(Color::Cyan));
    f.render_widget(to_text, chunks[1]);
}
