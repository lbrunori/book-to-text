use std::path::PathBuf;
use crate::fuzzy::FuzzyFinder;

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Input,
    Selection,
    Exporting,
    Success,
    Error,
}

#[derive(Clone, Copy, PartialEq)]
pub enum OutputFormat {
    PlainText,
    Markdown,
    Html,
}

pub struct Chapter {
    pub id: String,
    pub title: String,
    pub file_path: String,
    pub selected: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Focus {
    PathInput,
    LoadButton,
    FormatSelection,
    ChapterList,
    ActionButtons,
}

pub struct App {
    pub screen: Screen,
    pub epub_path: String,
    pub epub_title: String,
    pub chapters: Vec<Chapter>,
    pub format: OutputFormat,
    pub cursor: usize,
    pub focus: Focus,
    pub error_message: String,
    pub success_message: String,
    pub exported_count: usize,
    pub output_dir: PathBuf,
    pub scroll_offset: usize,
    pub fuzzy: FuzzyFinder,
}

impl Default for App {
    fn default() -> Self {
        Self {
            screen: Screen::Input,
            epub_path: String::new(),
            epub_title: String::new(),
            chapters: Vec::new(),
            format: OutputFormat::PlainText,
            cursor: 0,
            focus: Focus::PathInput,
            error_message: String::new(),
            success_message: String::new(),
            exported_count: 0,
            output_dir: PathBuf::new(),
            scroll_offset: 0,
            fuzzy: FuzzyFinder::new(),
        }
    }
}

impl App {
    pub fn selected_count(&self) -> usize {
        self.chapters.iter().filter(|c| c.selected).count()
    }

    pub fn total_count(&self) -> usize {
        self.chapters.len()
    }

    pub fn select_all(&mut self) {
        for ch in &mut self.chapters {
            ch.selected = true;
        }
    }

    pub fn deselect_all(&mut self) {
        for ch in &mut self.chapters {
            ch.selected = false;
        }
    }

    pub fn toggle_current(&mut self) {
        if self.cursor < self.chapters.len() {
            self.chapters[self.cursor].selected = !self.chapters[self.cursor].selected;
        }
    }

    pub fn move_cursor_up(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.ensure_cursor_visible();
        }
    }

    pub fn move_cursor_down(&mut self) {
        if self.cursor + 1 < self.chapters.len() {
            self.cursor += 1;
            self.ensure_cursor_visible();
        }
    }

    fn ensure_cursor_visible(&mut self) {
        let visible_lines = 8;
        if self.cursor < self.scroll_offset {
            self.scroll_offset = self.cursor;
        } else if self.cursor >= self.scroll_offset + visible_lines {
            self.scroll_offset = self.cursor - visible_lines + 1;
        }
    }

    pub fn cycle_format_forward(&mut self) {
        self.format = match self.format {
            OutputFormat::PlainText => OutputFormat::Markdown,
            OutputFormat::Markdown => OutputFormat::Html,
            OutputFormat::Html => OutputFormat::PlainText,
        };
    }

    pub fn cycle_format_backward(&mut self) {
        self.format = match self.format {
            OutputFormat::PlainText => OutputFormat::Html,
            OutputFormat::Markdown => OutputFormat::PlainText,
            OutputFormat::Html => OutputFormat::Markdown,
        };
    }

    pub fn reset(&mut self) {
        self.screen = Screen::Input;
        self.epub_path.clear();
        self.epub_title.clear();
        self.chapters.clear();
        self.cursor = 0;
        self.focus = Focus::PathInput;
        self.error_message.clear();
        self.success_message.clear();
        self.exported_count = 0;
        self.scroll_offset = 0;
        self.fuzzy = FuzzyFinder::new();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_app() -> App {
        let mut app = App::default();
        app.chapters = vec![
            Chapter { id: "1".into(), title: "Ch1".into(), file_path: "ch1.xhtml".into(), selected: false },
            Chapter { id: "2".into(), title: "Ch2".into(), file_path: "ch2.xhtml".into(), selected: false },
            Chapter { id: "3".into(), title: "Ch3".into(), file_path: "ch3.xhtml".into(), selected: false },
            Chapter { id: "4".into(), title: "Ch4".into(), file_path: "ch4.xhtml".into(), selected: false },
            Chapter { id: "5".into(), title: "Ch5".into(), file_path: "ch5.xhtml".into(), selected: false },
        ];
        app
    }

    #[test]
    fn test_app_default_state() {
        let app = App::default();
        assert!(matches!(app.screen, Screen::Input));
        assert!(matches!(app.focus, Focus::PathInput));
        assert!(app.chapters.is_empty());
        assert!(app.epub_path.is_empty());
    }

    #[test]
    fn test_selected_count() {
        let mut app = create_test_app();
        app.chapters[0].selected = true;
        app.chapters[2].selected = true;
        app.chapters[4].selected = true;
        assert_eq!(app.selected_count(), 3);
    }

    #[test]
    fn test_select_all() {
        let mut app = create_test_app();
        app.select_all();
        assert_eq!(app.selected_count(), 5);
    }

    #[test]
    fn test_deselect_all() {
        let mut app = create_test_app();
        app.select_all();
        app.deselect_all();
        assert_eq!(app.selected_count(), 0);
    }

    #[test]
    fn test_toggle_current() {
        let mut app = create_test_app();
        app.cursor = 0;
        assert!(!app.chapters[0].selected);
        app.toggle_current();
        assert!(app.chapters[0].selected);
        app.toggle_current();
        assert!(!app.chapters[0].selected);
    }

    #[test]
    fn test_move_cursor_bounds() {
        let mut app = create_test_app();
        app.cursor = 0;
        app.move_cursor_up();
        assert_eq!(app.cursor, 0);

        app.cursor = 4;
        app.move_cursor_down();
        assert_eq!(app.cursor, 4);
    }

    #[test]
    fn test_cycle_format() {
        let mut app = App::default();
        assert!(matches!(app.format, OutputFormat::PlainText));
        app.cycle_format_forward();
        assert!(matches!(app.format, OutputFormat::Markdown));
        app.cycle_format_forward();
        assert!(matches!(app.format, OutputFormat::Html));
        app.cycle_format_forward();
        assert!(matches!(app.format, OutputFormat::PlainText));
    }

    #[test]
    fn test_cycle_format_backward() {
        let mut app = App::default();
        app.cycle_format_backward();
        assert!(matches!(app.format, OutputFormat::Html));
        app.cycle_format_backward();
        assert!(matches!(app.format, OutputFormat::Markdown));
        app.cycle_format_backward();
        assert!(matches!(app.format, OutputFormat::PlainText));
    }

    #[test]
    fn test_reset() {
        let mut app = create_test_app();
        app.screen = Screen::Selection;
        app.epub_path = "/path/to/book.epub".into();
        app.epub_title = "Test Book".into();
        app.error_message = "Some error".into();
        app.reset();
        assert!(matches!(app.screen, Screen::Input));
        assert!(app.epub_path.is_empty());
        assert!(app.epub_title.is_empty());
        assert!(app.chapters.is_empty());
        assert!(app.error_message.is_empty());
    }

    #[test]
    fn test_total_count() {
        let app = create_test_app();
        assert_eq!(app.total_count(), 5);
    }
}
