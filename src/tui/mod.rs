use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};
use std::{io, path::Path};

use crate::tui::app::{App, Screen, Focus, OutputFormat};
use crate::tui::ui;
use crate::epub;
use crate::export;
use crate::converter;

pub fn run() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::default();
    let result = run_main_loop(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    result
}

fn run_main_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Result<()> {
    loop {
        terminal.draw(|frame| ui::render(frame, app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match app.screen {
                Screen::Input => handle_input_screen(app, key.code),
                Screen::Selection => handle_selection_screen(app, key.code),
                Screen::Exporting => continue,
                Screen::Success => handle_success_screen(app, key.code),
                Screen::Error => handle_error_screen(app, key.code),
            }

            if matches!(key.code, KeyCode::Char('q')) {
                return Ok(());
            }
        }
    }
}

fn handle_input_screen(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Tab => {
            app.focus = match app.focus {
                Focus::PathInput => Focus::LoadButton,
                Focus::LoadButton => Focus::PathInput,
                _ => Focus::PathInput,
            };
        }
        KeyCode::Enter => {
            if app.focus == Focus::LoadButton || app.focus == Focus::PathInput {
                if app.fuzzy.has_results() && app.fuzzy.cursor < app.fuzzy.candidates.len() {
                    app.epub_path = app.fuzzy.select_current().unwrap_or_default();
                }
                if !app.epub_path.is_empty() {
                    load_epub(app);
                }
            }
        }
        KeyCode::Up => {
            if app.focus == Focus::PathInput && app.fuzzy.has_results() {
                app.fuzzy.move_cursor_up();
            }
        }
        KeyCode::Down => {
            if app.focus == Focus::PathInput && app.fuzzy.has_results() {
                app.fuzzy.move_cursor_down();
            }
        }
        KeyCode::Char(c) if app.focus == Focus::PathInput => {
            app.epub_path.push(c);
            app.fuzzy.set_query(&app.epub_path);
            if let Some(home) = dirs::home_dir() {
                app.fuzzy.search(&home);
            }
        }
        KeyCode::Backspace if app.focus == Focus::PathInput => {
            app.epub_path.pop();
            app.fuzzy.set_query(&app.epub_path);
            if let Some(home) = dirs::home_dir() {
                app.fuzzy.search(&home);
            }
        }
        KeyCode::Esc => {
            app.reset();
        }
        _ => {}
    }
}

fn load_epub(app: &mut App) {
    app.error_message.clear();

    match epub::load_epub(&app.epub_path) {
        Ok((_doc, chapters, title)) => {
            app.epub_title = title;
            app.chapters = chapters
                .into_iter()
                .map(|ch| crate::tui::app::Chapter {
                    id: ch.id,
                    title: ch.title,
                    file_path: ch.file_path,
                    selected: true,
                })
                .collect();
            app.output_dir = Path::new(&app.epub_path)
                .parent()
                .unwrap_or(Path::new("."))
                .to_path_buf();
            app.screen = Screen::Selection;
            app.focus = Focus::FormatSelection;
            app.cursor = 0;
            app.scroll_offset = 0;
        }
        Err(e) => {
            app.error_message = e.to_string();
        }
    }
}

fn handle_selection_screen(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Tab => {
            app.focus = match app.focus {
                Focus::FormatSelection => Focus::ChapterList,
                Focus::ChapterList => Focus::ActionButtons,
                Focus::ActionButtons => Focus::FormatSelection,
                _ => Focus::FormatSelection,
            };
        }
        KeyCode::Up => {
            match app.focus {
                Focus::FormatSelection => app.cycle_format_backward(),
                Focus::ChapterList => app.move_cursor_up(),
                _ => {}
            }
        }
        KeyCode::Down => {
            match app.focus {
                Focus::FormatSelection => app.cycle_format_forward(),
                Focus::ChapterList => app.move_cursor_down(),
                _ => {}
            }
        }
        KeyCode::Char(' ') => {
            if app.focus == Focus::ChapterList {
                app.toggle_current();
            }
        }
        KeyCode::Char('a') => {
            app.select_all();
        }
        KeyCode::Char('n') => {
            app.deselect_all();
        }
        KeyCode::Enter => {
            if app.focus == Focus::ActionButtons && app.selected_count() > 0 {
                do_export(app);
            }
        }
        KeyCode::Esc => {
            app.reset();
        }
        _ => {}
    }
}

fn do_export(app: &mut App) {
    app.screen = Screen::Exporting;

    let format = match app.format {
        OutputFormat::PlainText => converter::OutputFormat::PlainText,
        OutputFormat::Markdown => converter::OutputFormat::Markdown,
        OutputFormat::Html => converter::OutputFormat::Html,
    };

    let chapters_data: Vec<(String, String, bool)> = app.chapters
        .iter()
        .map(|ch| (ch.id.clone(), ch.file_path.clone(), ch.selected))
        .collect();

    let mut doc = match crate::epub::EpubDoc::new(&app.epub_path) {
        Ok(d) => d,
        Err(e) => {
            app.error_message = format!("Failed to reopen EPUB: {}", e);
            app.screen = Screen::Error;
            return;
        }
    };

    let mut options = export::ExportOptions {
        doc: &mut doc,
        chapters: &chapters_data,
        format,
        output_dir: &app.output_dir,
        book_title: &app.epub_title,
    };

    match export::export_chapters(&mut options) {
        Ok(count) => {
            app.exported_count = count;
            app.screen = Screen::Success;
        }
        Err(e) => {
            app.error_message = e.to_string();
            app.screen = Screen::Error;
        }
    }
}

fn handle_success_screen(app: &mut App, key: KeyCode) {
    if key == KeyCode::Enter {
        app.reset();
    }
}

fn handle_error_screen(app: &mut App, key: KeyCode) {
    if key == KeyCode::Enter {
        app.error_message.clear();
        if app.chapters.is_empty() {
            app.screen = Screen::Input;
            app.focus = Focus::PathInput;
        } else {
            app.screen = Screen::Selection;
            app.focus = Focus::ChapterList;
        }
    }
}
