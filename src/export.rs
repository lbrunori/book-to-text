use std::fs;
use std::path::Path;
use anyhow::{Context, Result};
use crate::converter;
use crate::epub::EpubDocument;

pub struct ExportOptions<'a> {
    pub doc: &'a mut EpubDocument,
    pub chapters: &'a [(String, String, bool)],
    pub format: converter::OutputFormat,
    pub output_dir: &'a Path,
    pub book_title: &'a str,
}

pub fn export_chapters(options: &mut ExportOptions) -> Result<usize> {
    if !options.output_dir.exists() {
        anyhow::bail!("Output directory does not exist: {}", options.output_dir.display());
    }

    let mut exported = 0;
    let safe_title = sanitize_filename(options.book_title);

    for (i, (_id, file_path, selected)) in options.chapters.iter().enumerate() {
        if !selected {
            continue;
        }

        let html = options.doc.get_resource_str_by_path(file_path)
            .context(format!("Failed to read chapter: {}", file_path))?;

        let content = converter::convert(&html, &options.format);

        let filename = format!("{}_ch_{:02}.txt", safe_title, i + 1);
        let output_path = options.output_dir.join(&filename);

        fs::write(&output_path, &content)
            .context(format!("Failed to write: {}", output_path.display()))?;

        exported += 1;
    }

    Ok(exported)
}

pub fn sanitize_filename(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-' || *c == ' ')
        .take(50)
        .collect::<String>()
        .trim()
        .replace(' ', "_")
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_filename_basic() {
        let result = sanitize_filename("My Book");
        assert_eq!(result, "my_book");
    }

    #[test]
    fn test_sanitize_filename_special_chars() {
        let result = sanitize_filename("My Book: A & B!");
        assert_eq!(result, "my_book_a__b");
    }

    #[test]
    fn test_sanitize_filename_preserves_underscore_and_dash() {
        let result = sanitize_filename("my-book_title");
        assert_eq!(result, "my-book_title");
    }

    #[test]
    fn test_sanitize_filename_truncates_long_names() {
        let long_name = "a".repeat(100);
        let result = sanitize_filename(&long_name);
        assert!(result.len() <= 50);
    }

    #[test]
    fn test_sanitize_filename_empty() {
        let result = sanitize_filename("");
        assert!(result.is_empty());
    }

    #[test]
    fn test_sanitize_filename_unicode() {
        let result = sanitize_filename("Cafe");
        assert_eq!(result, "cafe");
    }
}
