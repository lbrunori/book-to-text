use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
};

use crate::tui::app::{App, Screen, Focus, OutputFormat};
use crate::tui::theme::Theme;

pub fn render(frame: &mut Frame, app: &App) {
    let size = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(8),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(size);

    render_title(frame, chunks[0]);

    match app.screen {
        Screen::Input => render_input_screen(frame, app, chunks[1]),
        Screen::Selection => render_selection_screen(frame, app, chunks[1]),
        Screen::Exporting => render_exporting_screen(frame, app, chunks[1]),
        Screen::Success => render_success_screen(frame, app, chunks[1]),
        Screen::Error => render_error_screen(frame, app, chunks[1]),
    }

    render_status_bar(frame, app, chunks[2]);
}

fn render_title(frame: &mut Frame, area: Rect) {
    let title_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Theme::border())
        .style(Style::default().bg(Theme::BG_DARK));

    frame.render_widget(title_block, area);

    let inner = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(6),
            Constraint::Length(1),
        ])
        .split(area);

     let ascii_art = Text::from(vec![
        Line::from(Span::styled(
            r#"  ____                  _      ___   _____                 _    "#,
            Theme::accent(),
        )),
        Line::from(Span::styled(
            r#" | __ )   ___    ___   | | __ |_  ) |_   _|  ___  __  __  | |_  "#,
            Theme::accent(),
        )),
        Line::from(Span::styled(
            r#" |  _ \  / _ \  / _ \  | |/ /  / /    | |   / _ \ \ \/ /  | __| "#,
            Theme::accent(),
        )),
        Line::from(Span::styled(
            r#" | |_) || (_) || (_) | |   <  / /_    | |  |  __/  >  <   | |_  "#,
            Theme::accent(),
        )),
        Line::from(Span::styled(
            r#" |____/  \___/  \___/  |_|\_\|____|   |_|   \___| /_/\_\   \__| "#,
            Theme::accent(),
        )),
        Line::from(Span::styled(
            r#"                                                                "#,
            Theme::accent(),
        )),
    ]);

    frame.render_widget(ascii_art, inner[0]);

    let subtitle = Paragraph::new("EPUB to Text Chapter Extractor")
        .style(Theme::secondary_text())
        .alignment(Alignment::Center);

    frame.render_widget(subtitle, inner[1]);
}

fn render_input_screen(frame: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(8),
            Constraint::Length(3),
        ])
        .split(area);

    let is_focused = app.focus == Focus::PathInput;
    let border_style = if is_focused {
        Theme::highlight()
    } else {
        Theme::border()
    };

    let input_block = Block::default()
        .title(" EPUB Path (type to search) ")
        .borders(Borders::ALL)
        .border_style(border_style);

    let input_text = if app.epub_path.is_empty() {
        "Type to search .epub files..."
    } else {
        &app.epub_path
    };

    let input_style = if is_focused {
        Theme::accent()
    } else {
        Theme::default_text()
    };

    let cursor_pos = if is_focused {
        app.epub_path.len() as u16
    } else {
        0
    };

    let input = Paragraph::new(input_text)
        .block(input_block)
        .style(input_style)
        .wrap(Wrap { trim: false });

    frame.render_widget(input, chunks[0]);

    if is_focused {
        let inner_area = chunks[0].inner(ratatui::layout::Margin { vertical: 1, horizontal: 1 });
        frame.set_cursor_position((inner_area.x + cursor_pos, inner_area.y));
    }

    render_fuzzy_results(frame, app, chunks[1]);

    let is_load_focused = app.focus == Focus::LoadButton;
    let load_style = if is_load_focused {
        Style::default()
            .fg(Theme::BG_DARK)
            .bg(Theme::HIGHLIGHT)
            .add_modifier(Modifier::BOLD)
    } else {
        Theme::highlight()
    };

    let load_text = Span::styled(">> Load EPUB <<", load_style);
    let load = Paragraph::new(load_text)
        .alignment(Alignment::Center);

    frame.render_widget(load, chunks[2]);

    if !app.error_message.is_empty() {
        let error_block = Block::default()
            .title(" Error ")
            .borders(Borders::ALL)
            .border_style(Theme::error());

        let error = Paragraph::new(app.error_message.as_str())
            .style(Theme::error())
            .block(error_block)
            .wrap(Wrap { trim: true });

        frame.render_widget(error, chunks[2]);
    }
}

fn render_fuzzy_results(frame: &mut Frame, app: &App, area: Rect) {
    if app.fuzzy.candidates.is_empty() && app.epub_path.is_empty() {
        let hint = Paragraph::new("Start typing to search for .epub files in your home directory")
            .style(Theme::secondary_text())
            .alignment(Alignment::Center);
        frame.render_widget(hint, area);
        return;
    }

    if app.fuzzy.candidates.is_empty() {
        let no_results = Paragraph::new("No .epub files found matching your query")
            .style(Theme::secondary_text())
            .alignment(Alignment::Center);
        frame.render_widget(no_results, area);
        return;
    }

    let header = format!(" Found {} .epub files ", app.fuzzy.result_count());
    
    let mut lines = Vec::new();
    
    let visible_start = app.fuzzy.scroll_offset;
    let visible_end = (visible_start + 6).min(app.fuzzy.candidates.len());

    for i in visible_start..visible_end {
        let path = &app.fuzzy.candidates[i];
        let is_cursor = i == app.fuzzy.cursor;
        
        let file_name = path.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        
        let dir_path = path.parent()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();

        let style = if is_cursor {
            Theme::selected()
        } else {
            Theme::default_text()
        };

        let cursor_indicator = if is_cursor { "▸" } else { " " };

        lines.push(Line::from(vec![
            Span::styled(cursor_indicator, Theme::highlight()),
            Span::raw(" "),
            Span::styled(file_name, style),
            Span::styled(format!(" ({})", dir_path), Theme::secondary_text()),
        ]));
    }

    let block = Block::default()
        .title(header)
        .borders(Borders::ALL)
        .border_style(Theme::border());

    let paragraph = Paragraph::new(Text::from(lines))
        .block(block)
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, area);
}

fn render_selection_screen(frame: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(6),
            Constraint::Length(1),
            Constraint::Min(8),
            Constraint::Length(3),
        ])
        .split(area);

    render_format_selection(frame, app, chunks[0]);

    let separator = Paragraph::new("─".repeat(area.width as usize))
        .style(Theme::border());
    frame.render_widget(separator, chunks[1]);

    render_chapter_list(frame, app, chunks[2]);

    render_action_buttons(frame, app, chunks[3]);
}

fn render_format_selection(frame: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focus == Focus::FormatSelection;

    let formats = [
        ("Texto plano", OutputFormat::PlainText),
        ("Markdown", OutputFormat::Markdown),
        ("HTML", OutputFormat::Html),
    ];

    let mut lines = Vec::new();
    lines.push(Line::from(Span::styled(
        "Formato de salida:",
        Theme::accent(),
    )));

    for (label, format) in &formats {
        let selected = app.format == *format;
        let indicator = if selected { "●" } else { "○" };
        let style = if selected && is_focused {
            Theme::selected()
        } else if selected {
            Theme::success()
        } else {
            Theme::default_text()
        };
        lines.push(Line::from(vec![
            Span::raw("  "),
            Span::styled(indicator, style),
            Span::raw(" "),
            Span::styled(*label, style),
        ]));
    }

    let block = Block::default()
        .title(" Format ")
        .borders(Borders::ALL)
        .border_style(if is_focused { Theme::highlight() } else { Theme::border() });

    let paragraph = Paragraph::new(Text::from(lines))
        .block(block);

    frame.render_widget(paragraph, area);
}

fn render_chapter_list(frame: &mut Frame, app: &App, area: Rect) {
    let is_focused = app.focus == Focus::ChapterList;

    let header = format!(
        " Capitulos ({} seleccionados de {}) ",
        app.selected_count(),
        app.total_count()
    );

    let mut lines = Vec::new();

    let visible_start = app.scroll_offset;
    let visible_end = (visible_start + 8).min(app.chapters.len());

    for i in visible_start..visible_end {
        let chapter = &app.chapters[i];
        let is_cursor = i == app.cursor;
        let indicator = if chapter.selected { "●" } else { "○" };

        let style = if is_cursor && is_focused {
            Theme::selected()
        } else if chapter.selected {
            Theme::success()
        } else {
            Theme::default_text()
        };

        let cursor_indicator = if is_cursor && is_focused { "▸" } else { " " };

        lines.push(Line::from(vec![
            Span::raw("  "),
            Span::styled(cursor_indicator, Theme::highlight()),
            Span::raw(" "),
            Span::styled(indicator, style),
            Span::raw(" "),
            Span::styled(format!("{:02}. {}", i + 1, chapter.title), style),
        ]));
    }

    if app.chapters.is_empty() {
        lines.push(Line::from(Span::styled(
            "  No chapters available",
            Theme::secondary_text(),
        )));
    }

    let block = Block::default()
        .title(header)
        .borders(Borders::ALL)
        .border_style(if is_focused { Theme::highlight() } else { Theme::border() });

    let paragraph = Paragraph::new(Text::from(lines))
        .block(block)
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, area);
}

fn render_action_buttons(frame: &mut Frame, app: &App, area: Rect) {
    let mut actions = Vec::new();

    actions.push(Line::from(vec![
        Span::styled("[a] ", Theme::highlight()),
        Span::styled("Select All", Theme::secondary_text()),
        Span::raw("    "),
        Span::styled("[n] ", Theme::highlight()),
        Span::styled("Deselect All", Theme::secondary_text()),
        Span::raw("    "),
        Span::styled("[Space] ", Theme::highlight()),
        Span::styled("Toggle", Theme::secondary_text()),
    ]));

    if app.selected_count() > 0 {
        actions.push(Line::from(vec![
            Span::styled("[Enter] ", Theme::highlight()),
            Span::styled("Export ", Theme::success()),
            Span::raw(format!("{} chapters", app.selected_count())),
            Span::raw("    "),
            Span::styled("[Esc] ", Theme::highlight()),
            Span::styled("Back", Theme::secondary_text()),
        ]));
    } else {
        actions.push(Line::from(vec![
            Span::styled("[Esc] ", Theme::highlight()),
            Span::styled("Back", Theme::secondary_text()),
        ]));
    }

    let paragraph = Paragraph::new(Text::from(actions))
        .alignment(Alignment::Center);

    frame.render_widget(paragraph, area);
}

fn render_exporting_screen(frame: &mut Frame, _app: &App, area: Rect) {
    let block = Block::default()
        .title(" Exporting ")
        .borders(Borders::ALL)
        .border_style(Theme::highlight());

    let text = Text::from(vec![
        Line::from(""),
        Line::from(Span::styled(
            "Exporting chapters...",
            Theme::accent(),
        )),
        Line::from(""),
    ]);

    let paragraph = Paragraph::new(text)
        .block(block)
        .alignment(Alignment::Center);

    frame.render_widget(paragraph, area);
}

fn render_success_screen(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(" Success ")
        .borders(Borders::ALL)
        .border_style(Theme::success());

    let text = Text::from(vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("{} {} chapters exported successfully!", "✓", app.exported_count),
            Theme::success(),
        )),
        Line::from(""),
        Line::from(Span::styled(
            format!("Output directory: {}", app.output_dir.display()),
            Theme::default_text(),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Press [Enter] to export another file",
            Theme::secondary_text(),
        )),
        Line::from(Span::styled(
            "Press [q] to quit",
            Theme::secondary_text(),
        )),
    ]);

    let paragraph = Paragraph::new(text)
        .block(block)
        .alignment(Alignment::Center);

    frame.render_widget(paragraph, area);
}

fn render_error_screen(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::default()
        .title(" Error ")
        .borders(Borders::ALL)
        .border_style(Theme::error());

    let text = Text::from(vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("x {}", app.error_message),
            Theme::error(),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Press [Enter] to go back",
            Theme::secondary_text(),
        )),
    ]);

    let paragraph = Paragraph::new(text)
        .block(block)
        .alignment(Alignment::Center);

    frame.render_widget(paragraph, area);
}

fn render_status_bar(frame: &mut Frame, app: &App, area: Rect) {
    let hints = match app.screen {
        Screen::Input => {
            "Tab: Toggle Focus  |  Type: Search .epub files  |  ↑/↓: Navigate results  |  Enter: Select/Load  |  q: Quit"
        }
        Screen::Selection => {
            "Tab: Next Section  |  Up/Down: Navigate  |  Space: Toggle  |  a: All  |  n: None  |  Enter: Export  |  q: Quit"
        }
        Screen::Success => "Enter: New file  |  q: Quit",
        Screen::Error => "Enter: Go back  |  q: Quit",
        Screen::Exporting => "Please wait...",
    };

    let status_bar = Block::default()
        .borders(Borders::ALL)
        .border_style(Theme::border())
        .style(Style::default().bg(Theme::BG_DARK));

    let status = Paragraph::new(hints)
        .style(Theme::secondary_text())
        .alignment(Alignment::Center)
        .block(status_bar);

    frame.render_widget(status, area);
}
