#[test]
fn test_converter_plain_text() {
    use b2text::converter;

    let html = r#"<html><head><title>Test</title></head><body><p>Hello World</p></body></html>"#;
    let result = converter::convert(&html, &converter::OutputFormat::PlainText);
    assert!(result.contains("Hello World"));
    assert!(!result.contains("<p>"));
}

#[test]
fn test_converter_markdown() {
    use b2text::converter;

    let html = r#"<html><head><title>Test</title></head><body><h1>Title</h1><p>Content</p></body></html>"#;
    let result = converter::convert(&html, &converter::OutputFormat::Markdown);
    assert!(result.contains("Title"));
    assert!(result.contains("Content"));
}

#[test]
fn test_converter_html() {
    use b2text::converter;

    let html = r#"<html><head><title>Test</title></head><body><p>Content</p></body></html>"#;
    let result = converter::convert(&html, &converter::OutputFormat::Html);
    assert!(result.contains("<p>Content</p>"));
}

#[test]
fn test_export_sanitize_filename() {
    use b2text::export;

    assert_eq!(export::sanitize_filename("My Book"), "my_book");
    assert_eq!(export::sanitize_filename("Test: Special & Chars!"), "test_special__chars");
    assert_eq!(export::sanitize_filename("keep-dash_and_under"), "keep-dash_and_under");
}

#[test]
fn test_epub_extract_html_title() {
    use b2text::epub;

    let html = r#"<html><head><title>Chapter Title</title></head></html>"#;
    let result = epub::extract_html_title(html);
    assert_eq!(result, Some("Chapter Title".to_string()));

    let html_empty = r#"<html><head><title></title></head></html>"#;
    let result = epub::extract_html_title(html_empty);
    assert_eq!(result, None);
}

#[test]
fn test_app_state_management() {
    use b2text::tui::app::{App, Chapter, Screen, Focus};

    let mut app = App::default();
    assert!(matches!(app.screen, Screen::Input));
    assert!(matches!(app.focus, Focus::PathInput));

    app.chapters = vec![
        Chapter { id: "1".into(), title: "Ch1".into(), file_path: "ch1.xhtml".into(), selected: false },
        Chapter { id: "2".into(), title: "Ch2".into(), file_path: "ch2.xhtml".into(), selected: true },
    ];

    assert_eq!(app.selected_count(), 1);
    assert_eq!(app.total_count(), 2);

    app.select_all();
    assert_eq!(app.selected_count(), 2);

    app.deselect_all();
    assert_eq!(app.selected_count(), 0);
}

#[test]
fn test_app_format_cycling() {
    use b2text::tui::app::{App, OutputFormat};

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
fn test_app_cursor_navigation() {
    use b2text::tui::app::{App, Chapter};

    let mut app = App::default();
    app.chapters = (0..5)
        .map(|i| Chapter {
            id: i.to_string(),
            title: format!("Chapter {}", i + 1),
            file_path: format!("ch{}.xhtml", i + 1),
            selected: false,
        })
        .collect();

    assert_eq!(app.cursor, 0);
    app.move_cursor_down();
    assert_eq!(app.cursor, 1);
    app.move_cursor_down();
    assert_eq!(app.cursor, 2);

    app.cursor = 0;
    app.move_cursor_up();
    assert_eq!(app.cursor, 0);

    app.cursor = 4;
    app.move_cursor_down();
    assert_eq!(app.cursor, 4);
}

#[test]
fn test_app_reset() {
    use b2text::tui::app::{App, Chapter, Screen, Focus};

    let mut app = App::default();
    app.screen = Screen::Selection;
    app.epub_path = "/path/to/book.epub".into();
    app.epub_title = "Test".into();
    app.chapters = vec![Chapter {
        id: "1".into(),
        title: "Ch1".into(),
        file_path: "ch1.xhtml".into(),
        selected: true,
    }];
    app.error_message = "Error".into();

    app.reset();

    assert!(matches!(app.screen, Screen::Input));
    assert!(matches!(app.focus, Focus::PathInput));
    assert!(app.epub_path.is_empty());
    assert!(app.chapters.is_empty());
    assert!(app.error_message.is_empty());
}

#[test]
fn test_converter_empty_input() {
    use b2text::converter;

    assert!(converter::convert("", &converter::OutputFormat::PlainText).is_empty());
    assert!(converter::convert("", &converter::OutputFormat::Markdown).is_empty());
    assert!(converter::convert("", &converter::OutputFormat::Html).is_empty());
}

#[test]
fn test_converter_special_characters() {
    use b2text::converter;

    let html = "<p>&amp; &lt; &gt;</p>";
    let result = converter::convert(html, &converter::OutputFormat::PlainText);
    assert!(result.contains('&'));
}

#[test]
fn test_converter_nested_html() {
    use b2text::converter;

    let html = "<div><p><span>Nested text</span></p></div>";
    let result = converter::convert(html, &converter::OutputFormat::PlainText);
    assert!(result.contains("Nested text"));
}

#[test]
fn test_load_epub_nonexistent_file() {
    use b2text::epub::load_epub;

    let result = load_epub("/nonexistent/book.epub");
    assert!(result.is_err());
    let err = result.unwrap_err().to_string();
    assert!(err.contains("File not found"));
}

#[test]
fn test_app_toggle_current() {
    use b2text::tui::app::{App, Chapter};

    let mut app = App::default();
    app.chapters = vec![
        Chapter { id: "1".into(), title: "Ch1".into(), file_path: "ch1.xhtml".into(), selected: false },
    ];
    app.cursor = 0;

    assert!(!app.chapters[0].selected);
    app.toggle_current();
    assert!(app.chapters[0].selected);
    app.toggle_current();
    assert!(!app.chapters[0].selected);
}

#[test]
fn test_app_select_all_deselect_all() {
    use b2text::tui::app::{App, Chapter};

    let mut app = App::default();
    app.chapters = vec![
        Chapter { id: "1".into(), title: "Ch1".into(), file_path: "ch1.xhtml".into(), selected: false },
        Chapter { id: "2".into(), title: "Ch2".into(), file_path: "ch2.xhtml".into(), selected: false },
        Chapter { id: "3".into(), title: "Ch3".into(), file_path: "ch3.xhtml".into(), selected: false },
    ];

    assert_eq!(app.selected_count(), 0);
    app.select_all();
    assert_eq!(app.selected_count(), 3);
    app.deselect_all();
    assert_eq!(app.selected_count(), 0);
}

#[test]
fn test_app_format_backward_cycling() {
    use b2text::tui::app::{App, OutputFormat};

    let mut app = App::default();
    assert!(matches!(app.format, OutputFormat::PlainText));

    app.cycle_format_backward();
    assert!(matches!(app.format, OutputFormat::Html));

    app.cycle_format_backward();
    assert!(matches!(app.format, OutputFormat::Markdown));

    app.cycle_format_backward();
    assert!(matches!(app.format, OutputFormat::PlainText));
}

#[test]
fn test_converter_with_tables() {
    use b2text::converter;

    let html = "<table><tr><td>Cell 1</td><td>Cell 2</td></tr></table>";
    let result = converter::convert(html, &converter::OutputFormat::PlainText);
    assert!(result.contains("Cell 1"));
    assert!(result.contains("Cell 2"));
}

#[test]
fn test_converter_markdown_lists() {
    use b2text::converter;

    let html = "<ul><li>Item 1</li><li>Item 2</li></ul>";
    let result = converter::convert(html, &converter::OutputFormat::Markdown);
    assert!(result.contains("Item 1"));
    assert!(result.contains("Item 2"));
}
