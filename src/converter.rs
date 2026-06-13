pub enum OutputFormat {
    PlainText,
    Markdown,
    Html,
}

pub fn convert(html: &str, format: &OutputFormat) -> String {
    match format {
        OutputFormat::PlainText => to_plain_text(html),
        OutputFormat::Markdown => to_markdown(html),
        OutputFormat::Html => to_clean_html(html),
    }
}

fn to_plain_text(html: &str) -> String {
    if html.trim().is_empty() {
        return String::new();
    }
    html2text::from_read(html.as_bytes(), 80)
        .unwrap_or_else(|_| html.to_string())
}

fn to_markdown(html: &str) -> String {
    if html.trim().is_empty() {
        return String::new();
    }
    html2md::parse_html(html)
}

fn to_clean_html(html: &str) -> String {
    if html.trim().is_empty() {
        return String::new();
    }
    html.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_plain_text_basic() {
        let html = "<p>Hello World</p>";
        let result = to_plain_text(html);
        assert!(result.contains("Hello World"));
        assert!(!result.contains("<p>"));
    }

    #[test]
    fn test_to_plain_text_with_formatting() {
        let html = "<h1>Title</h1><p>Paragraph with <strong>bold</strong></p>";
        let result = to_plain_text(html);
        assert!(result.contains("Title"));
        assert!(result.contains("Paragraph with"));
        assert!(result.contains("bold"));
    }

    #[test]
    fn test_to_markdown_basic() {
        let html = "<h1>Title</h1><p>Text</p>";
        let result = to_markdown(html);
        assert!(result.contains("Title"));
        assert!(result.contains("Text"));
    }

    #[test]
    fn test_to_markdown_lists() {
        let html = "<ul><li>Item 1</li><li>Item 2</li></ul>";
        let result = to_markdown(html);
        assert!(result.contains("Item 1"));
        assert!(result.contains("Item 2"));
    }

    #[test]
    fn test_to_clean_html_preserves_structure() {
        let html = "<html><head><title>Test</title></head><body><p>Hello</p></body></html>";
        let result = to_clean_html(html);
        assert!(result.contains("<html>"));
        assert!(result.contains("<p>Hello</p>"));
    }

    #[test]
    fn test_convert_empty_input() {
        let result = to_plain_text("");
        assert!(result.is_empty());

        let result = to_markdown("");
        assert!(result.is_empty());

        let result = to_clean_html("");
        assert!(result.is_empty());
    }

    #[test]
    fn test_convert_special_characters() {
        let html = "<p>&amp; &lt; &gt;</p>";
        let result = to_plain_text(html);
        assert!(result.contains('&'));
    }

    #[test]
    fn test_convert_nested_html() {
        let html = "<div><p><span>Nested text</span></p></div>";
        let result = to_plain_text(html);
        assert!(result.contains("Nested text"));
        assert!(!result.contains("<span>"));
    }

    #[test]
    fn test_convert_with_format_plain_text() {
        let html = "<h1>Test</h1><p>Content</p>";
        let result = convert(html, &OutputFormat::PlainText);
        assert!(result.contains("Test"));
        assert!(result.contains("Content"));
    }

    #[test]
    fn test_convert_with_format_markdown() {
        let html = "<h1>Test</h1><p>Content</p>";
        let result = convert(html, &OutputFormat::Markdown);
        assert!(result.contains("Test"));
    }

    #[test]
    fn test_convert_with_format_html() {
        let html = "<h1>Test</h1><p>Content</p>";
        let result = convert(html, &OutputFormat::Html);
        assert_eq!(result, html);
    }

    #[test]
    fn test_to_plain_text_with_tables() {
        let html = "<table><tr><td>Cell 1</td><td>Cell 2</td></tr></table>";
        let result = to_plain_text(html);
        assert!(result.contains("Cell 1"));
        assert!(result.contains("Cell 2"));
    }

    #[test]
    fn test_to_markdown_with_links() {
        let html = r#"<a href="http://example.com">Link</a>"#;
        let result = to_markdown(html);
        assert!(result.contains("Link"));
    }
}
