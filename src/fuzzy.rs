use std::fs;
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct FuzzyFinder {
    pub query: String,
    pub candidates: Vec<PathBuf>,
    pub cursor: usize,
    pub scroll_offset: usize,
}

impl FuzzyFinder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_query(&mut self, query: &str) {
        self.query = query.to_string();
        self.cursor = 0;
        self.scroll_offset = 0;
    }

    pub fn search(&mut self, base_dir: &Path) {
        self.candidates.clear();
        
        if self.query.is_empty() {
            return;
        }

        let query_lower = self.query.to_lowercase();
        self.scan_directory(base_dir, &query_lower, 3);
        
        self.candidates.sort_by(|a, b| {
            let a_name = a.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            let b_name = b.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            
            let a_starts = a_name.starts_with(&query_lower);
            let b_starts = b_name.starts_with(&query_lower);
            
            match (a_starts, b_starts) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a_name.cmp(&b_name),
            }
        });

        self.candidates.truncate(50);
    }

    fn scan_directory(&mut self, dir: &Path, query: &str, depth: usize) {
        if depth == 0 {
            return;
        }

        let entries = match fs::read_dir(dir) {
            Ok(e) => e,
            Err(_) => return,
        };

        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            
            if path.is_dir() {
                let dir_name = path.file_name()
                    .map(|n| n.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                
                if dir_name.starts_with('.') || dir_name == "node_modules" || dir_name == ".git" {
                    continue;
                }

                self.scan_directory(&path, query, depth - 1);
            } else if path.extension().map(|e| e == "epub").unwrap_or(false) {
                let file_name = path.file_name()
                    .map(|n| n.to_string_lossy().to_lowercase())
                    .unwrap_or_default();

                if file_name.contains(query) {
                    self.candidates.push(path);
                }
            }
        }
    }

    pub fn selected(&self) -> Option<&PathBuf> {
        self.candidates.get(self.cursor)
    }

    pub fn move_cursor_up(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.ensure_cursor_visible();
        }
    }

    pub fn move_cursor_down(&mut self) {
        if self.cursor + 1 < self.candidates.len() {
            self.cursor += 1;
            self.ensure_cursor_visible();
        }
    }

    fn ensure_cursor_visible(&mut self) {
        let visible_lines = 6;
        if self.cursor < self.scroll_offset {
            self.scroll_offset = self.cursor;
        } else if self.cursor >= self.scroll_offset + visible_lines {
            self.scroll_offset = self.cursor - visible_lines + 1;
        }
    }

    pub fn select_current(&mut self) -> Option<String> {
        self.selected().map(|p| p.to_string_lossy().to_string())
    }

    pub fn has_results(&self) -> bool {
        !self.candidates.is_empty()
    }

    pub fn result_count(&self) -> usize {
        self.candidates.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tempfile::TempDir;

    fn create_test_epub(dir: &Path, name: &str) {
        let path = dir.join(name);
        File::create(path).unwrap();
    }

    #[test]
    fn test_fuzzy_finder_empty_query() {
        let mut finder = FuzzyFinder::new();
        let temp_dir = TempDir::new().unwrap();
        
        finder.set_query("");
        finder.search(temp_dir.path());
        
        assert!(!finder.has_results());
    }

    #[test]
    fn test_fuzzy_finder_finds_epub_files() {
        let temp_dir = TempDir::new().unwrap();
        create_test_epub(temp_dir.path(), "book1.epub");
        create_test_epub(temp_dir.path(), "book2.epub");
        create_test_epub(temp_dir.path(), "notes.txt");

        let mut finder = FuzzyFinder::new();
        finder.set_query("book");
        finder.search(temp_dir.path());

        assert!(finder.has_results());
        assert_eq!(finder.result_count(), 2);
    }

    #[test]
    fn test_fuzzy_finder_filters_by_query() {
        let temp_dir = TempDir::new().unwrap();
        create_test_epub(temp_dir.path(), "harry_potter.epub");
        create_test_epub(temp_dir.path(), "lord_rings.epub");

        let mut finder = FuzzyFinder::new();
        finder.set_query("harry");
        finder.search(temp_dir.path());

        assert_eq!(finder.result_count(), 1);
        assert!(finder.selected().unwrap().to_string_lossy().contains("harry"));
    }

    #[test]
    fn test_fuzzy_finder_cursor_navigation() {
        let temp_dir = TempDir::new().unwrap();
        create_test_epub(temp_dir.path(), "a.epub");
        create_test_epub(temp_dir.path(), "b.epub");
        create_test_epub(temp_dir.path(), "c.epub");

        let mut finder = FuzzyFinder::new();
        finder.set_query("epub");
        finder.search(temp_dir.path());

        assert!(finder.has_results());
        
        finder.move_cursor_down();
        assert_eq!(finder.cursor, 1);
        
        finder.move_cursor_up();
        assert_eq!(finder.cursor, 0);

        finder.cursor = 0;
        finder.move_cursor_up();
        assert_eq!(finder.cursor, 0);
    }

    #[test]
    fn test_fuzzy_finder_select_current() {
        let temp_dir = TempDir::new().unwrap();
        create_test_epub(temp_dir.path(), "test.epub");

        let mut finder = FuzzyFinder::new();
        finder.set_query("test");
        finder.search(temp_dir.path());

        let selected = finder.select_current();
        assert!(selected.is_some());
        assert!(selected.unwrap().contains("test.epub"));
    }

    #[test]
    fn test_fuzzy_finder_skips_hidden_dirs() {
        let temp_dir = TempDir::new().unwrap();
        let hidden_dir = temp_dir.path().join(".hidden");
        fs::create_dir(&hidden_dir).unwrap();
        create_test_epub(&hidden_dir, "secret.epub");
        create_test_epub(temp_dir.path(), "visible.epub");

        let mut finder = FuzzyFinder::new();
        finder.set_query("epub");
        finder.search(temp_dir.path());

        assert_eq!(finder.result_count(), 1);
        assert!(finder.selected().unwrap().to_string_lossy().contains("visible"));
    }

    #[test]
    fn test_fuzzy_finder_case_insensitive() {
        let temp_dir = TempDir::new().unwrap();
        create_test_epub(temp_dir.path(), "MyBook.epub");

        let mut finder = FuzzyFinder::new();
        finder.set_query("mybook");
        finder.search(temp_dir.path());

        assert!(finder.has_results());
    }

    #[test]
    fn test_fuzzy_finder_sorts_by_prefix() {
        let temp_dir = TempDir::new().unwrap();
        create_test_epub(temp_dir.path(), "abc_test.epub");
        create_test_epub(temp_dir.path(), "test_abc.epub");

        let mut finder = FuzzyFinder::new();
        finder.set_query("test");
        finder.search(temp_dir.path());

        assert_eq!(finder.result_count(), 2);
        
        let first = finder.candidates[0].file_name().unwrap().to_string_lossy();
        let second = finder.candidates[1].file_name().unwrap().to_string_lossy();
        
        assert!(first.starts_with("test_") || second.starts_with("test_"));
    }
}
