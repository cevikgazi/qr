/// Geçmiş (history) yönetimi
use std::collections::VecDeque;
use crate::settings::QrSettings;

#[derive(Clone)]
pub struct HistoryEntry {
    pub text: String,
    pub settings: QrSettings,
}

pub struct History {
    entries: VecDeque<HistoryEntry>,
    max_size: usize,
}

impl History {
    pub fn new(max_size: usize) -> Self {
        Self {
            entries: VecDeque::with_capacity(max_size),
            max_size,
        }
    }

    pub fn add(&mut self, text: String, settings: QrSettings) {
        // Don't add if same as last entry
        if let Some(last) = self.entries.front() {
            if last.text == text && last.settings == settings {
                return;
            }
        }

        let entry = HistoryEntry { text, settings };
        self.entries.push_front(entry);

        // Keep only max_size entries
        while self.entries.len() > self.max_size {
            self.entries.pop_back();
        }
    }

    pub fn entries(&self) -> &VecDeque<HistoryEntry> {
        &self.entries
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

impl Default for History {
    fn default() -> Self {
        Self::new(10)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_history_add() {
        let mut history = History::new(5);
        let settings = QrSettings::default();

        history.add("test1".to_string(), settings);
        assert_eq!(history.len(), 1);

        history.add("test2".to_string(), settings);
        assert_eq!(history.len(), 2);
    }

    #[test]
    fn test_history_max_size() {
        let mut history = History::new(3);
        let settings = QrSettings::default();

        for i in 0..5 {
            history.add(format!("test{}", i), settings);
        }

        assert_eq!(history.len(), 3);
        // Most recent should be test4
        assert_eq!(history.entries().front().unwrap().text, "test4");
    }

    #[test]
    fn test_history_duplicate_prevention() {
        let mut history = History::new(5);
        let settings = QrSettings::default();

        history.add("test".to_string(), settings);
        history.add("test".to_string(), settings);

        assert_eq!(history.len(), 1);
    }

    #[test]
    fn test_history_clear() {
        let mut history = History::new(5);
        let settings = QrSettings::default();

        history.add("test".to_string(), settings);
        assert_eq!(history.len(), 1);

        history.clear();
        assert!(history.is_empty());
    }
}
