use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use anyhow::{Context, Result};
pub use epub::doc::EpubDoc;

pub type EpubDocument = EpubDoc<BufReader<File>>;

#[derive(Debug)]
pub struct ChapterInfo {
    pub id: String,
    pub title: String,
    pub file_path: String,
}

pub fn load_epub(path: &str) -> Result<(EpubDocument, Vec<ChapterInfo>, String)> {
    let path = Path::new(path);

    if !path.exists() {
        anyhow::bail!("File not found: {}", path.display());
    }

    let mut doc = EpubDoc::new(path).context("Failed to open EPUB file")?;

    let title = doc.mdata("title")
        .map(|m| m.value.clone())
        .unwrap_or_else(|| "Unknown".to_string());

    let spine_items: Vec<_> = doc.spine.iter()
        .map(|s| (s.idref.clone(), s.id.clone()))
        .collect();

    let chapters = extract_chapters(&mut doc, &spine_items);

    if chapters.is_empty() {
        anyhow::bail!("No chapters found in EPUB");
    }

    Ok((doc, chapters, title))
}

fn extract_chapters(doc: &mut EpubDocument, spine_items: &[(String, Option<String>)]) -> Vec<ChapterInfo> {
    let mut chapters = Vec::new();

    for (i, (idref, _id)) in spine_items.iter().enumerate() {
        let title = extract_title_from_idref(doc, idref)
            .unwrap_or_else(|| format!("Chapter {}", i + 1));

        let file_path = doc.resources.get(idref)
            .map(|r| r.path.to_string_lossy().to_string())
            .unwrap_or_else(|| idref.clone());

        chapters.push(ChapterInfo {
            id: idref.clone(),
            title,
            file_path,
        });
    }

    chapters
}

fn extract_title_from_idref(doc: &mut EpubDocument, idref: &str) -> Option<String> {
    let path = doc.resources.get(idref)
        .map(|r| r.path.clone())?;
    
    doc.get_resource_str_by_path(&path)
        .and_then(|content| extract_html_title(&content))
}

pub fn extract_html_title(html: &str) -> Option<String> {
    let start = html.find("<title>")?;
    let end = html.find("</title>")?;
    let title = &html[start + 7..end];
    let title = title.trim();
    if title.is_empty() {
        None
    } else {
        Some(title.to_string())
    }
}

pub fn get_chapter_content(doc: &mut EpubDocument, file_path: &str) -> Result<String> {
    let content = doc.get_resource_str_by_path(file_path)
        .context("Failed to read chapter content")?;
    Ok(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_html_title() {
        let html = r#"<html><head><title>My Chapter Title</title></head><body>...</body></html>"#;
        let result = extract_html_title(html);
        assert_eq!(result, Some("My Chapter Title".to_string()));
    }

    #[test]
    fn test_extract_html_title_empty() {
        let html = r#"<html><head><title></title></head><body>...</body></html>"#;
        let result = extract_html_title(html);
        assert_eq!(result, None);
    }

    #[test]
    fn test_extract_html_title_no_title_tag() {
        let html = r#"<html><head></head><body>...</body></html>"#;
        let result = extract_html_title(html);
        assert_eq!(result, None);
    }

    #[test]
    fn test_extract_html_title_with_whitespace() {
        let html = r#"<html><head><title>  Trimmed Title  </title></head></html>"#;
        let result = extract_html_title(html);
        assert_eq!(result, Some("Trimmed Title".to_string()));
    }

    #[test]
    fn test_load_epub_nonexistent_file() {
        let result = load_epub("/nonexistent/path/book.epub");
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("File not found"));
    }

    #[test]
    fn test_load_epub_invalid_file() {
        let result = load_epub("/dev/null");
        assert!(result.is_err());
    }
}
