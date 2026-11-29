use crate::tab::Tab;

/// Result of closing a tab in [`AppState`].
#[derive(Debug, PartialEq, Eq)]
pub enum CloseResult {
    /// No tab existed with the requested ID.
    NotFound,
    /// Closed a tab while other tabs remain open.
    Closed { new_active_index: usize },
    /// Closed the final tab; caller must open a replacement new-tab page.
    ClosedLast,
}

/// Top-level application state managing open tabs and the active tab index.
#[derive(Debug)]
pub struct AppState<V = wry::WebView> {
    pub tabs: Vec<Tab<V>>,
    pub active_tab: usize,
    pub closed_urls: Vec<String>,
    next_tab_id: u64,
}

impl<V> Default for AppState<V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V> AppState<V> {
    /// Create an empty [`AppState`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            tabs: Vec::new(),
            active_tab: 0,
            closed_urls: Vec::new(),
            next_tab_id: 1,
        }
    }

    /// Record a non-blank closed tab URL for `Ctrl+Shift+T` restore (bounded to 25 entries).
    pub fn push_closed_url(&mut self, url: &str) {
        let trimmed = url.trim();
        if trimmed.is_empty() || trimmed == "about:blank" {
            return;
        }
        if self.closed_urls.len() >= 25 {
            self.closed_urls.remove(0);
        }
        self.closed_urls.push(trimmed.to_string());
    }

    /// Pop the most recently closed tab URL, if any.
    pub fn pop_closed_url(&mut self) -> Option<String> {
        self.closed_urls.pop()
    }

    /// Allocate a monotonically increasing unique tab ID.
    pub fn allocate_tab_id(&mut self) -> u64 {
        let id = self.next_tab_id;
        self.next_tab_id += 1;
        id
    }

    /// Insert `tab` at `at_index` (or at the end if `None`) and make it active.
    pub fn open_tab(&mut self, tab: Tab<V>, at_index: Option<usize>) -> usize {
        let idx = match at_index {
            Some(pos) => pos.min(self.tabs.len()),
            None => self.tabs.len(),
        };
        self.tabs.insert(idx, tab);
        self.active_tab = idx;
        idx
    }

    /// Return a shared reference to the active tab, if any.
    #[must_use]
    pub fn active(&self) -> Option<&Tab<V>> {
        self.tabs.get(self.active_tab)
    }

    /// Return a mutable reference to a tab by its ID.
    pub fn tab_mut_by_id(&mut self, id: u64) -> Option<&mut Tab<V>> {
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    /// Switch to the tab with `id`, returning its index if found.
    pub fn switch_tab_by_id(&mut self, id: u64) -> Option<usize> {
        let idx = self.tabs.iter().position(|tab| tab.id == id)?;
        self.active_tab = idx;
        Some(idx)
    }

    /// Switch to the tab at `index`, returning `true` if `index` is valid.
    pub fn switch_tab_index(&mut self, index: usize) -> bool {
        if index < self.tabs.len() {
            self.active_tab = index;
            true
        } else {
            false
        }
    }

    /// Cycle forward to the next tab (wrapping around).
    pub fn next_tab(&mut self) -> usize {
        if !self.tabs.is_empty() {
            self.active_tab = (self.active_tab + 1) % self.tabs.len();
        }
        self.active_tab
    }

    /// Cycle backward to the previous tab (wrapping around).
    pub fn prev_tab(&mut self) -> usize {
        if !self.tabs.is_empty() {
            self.active_tab = (self.active_tab + self.tabs.len() - 1) % self.tabs.len();
        }
        self.active_tab
    }

    /// Close the tab with `id`.
    pub fn close_tab_by_id(&mut self, id: u64) -> CloseResult {
        let Some(pos) = self.tabs.iter().position(|tab| tab.id == id) else {
            return CloseResult::NotFound;
        };

        let removed = self.tabs.remove(pos);
        self.push_closed_url(&removed.url);
        if self.tabs.is_empty() {
            self.active_tab = 0;
            return CloseResult::ClosedLast;
        }

        if pos < self.active_tab {
            self.active_tab -= 1;
        } else if pos == self.active_tab {
            self.active_tab = pos.min(self.tabs.len() - 1);
        }

        CloseResult::Closed {
            new_active_index: self.active_tab,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_dummy(state: &mut AppState<()>, at_index: Option<usize>) -> u64 {
        let id = state.allocate_tab_id();
        state.open_tab(Tab::new(id, ()), at_index);
        id
    }

    #[test]
    fn tabs_opening_at_index() {
        let mut state = AppState::new();
        let id1 = open_dummy(&mut state, None);
        let id2 = open_dummy(&mut state, None);
        let id3 = open_dummy(&mut state, Some(1));

        let ids: Vec<u64> = state.tabs.iter().map(|t| t.id).collect();
        assert_eq!(ids, vec![id1, id3, id2]);
        assert_eq!(state.active_tab, 1);
        assert_eq!(state.active().map(|t| t.id), Some(id3));
    }

    #[test]
    fn tabs_closing_active_tab_and_inactive_tab() {
        let mut state = AppState::new();
        let id1 = open_dummy(&mut state, None);
        let id2 = open_dummy(&mut state, None);
        let id3 = open_dummy(&mut state, None);
        assert_eq!(state.active_tab, 2);

        // Close inactive tab before active tab: active tab (id3) stays active.
        let res = state.close_tab_by_id(id1);
        assert!(matches!(
            res,
            CloseResult::Closed {
                new_active_index: 1,
                ..
            }
        ));
        assert_eq!(state.active().map(|t| t.id), Some(id3));

        // Close active tab (id3): active moves to remaining tab id2.
        let res = state.close_tab_by_id(id3);
        assert!(matches!(
            res,
            CloseResult::Closed {
                new_active_index: 0,
                ..
            }
        ));
        assert_eq!(state.active().map(|t| t.id), Some(id2));
    }

    #[test]
    fn tabs_closing_last_tab_signals_replacement() {
        let mut state = AppState::new();
        let id1 = open_dummy(&mut state, None);

        let res = state.close_tab_by_id(id1);
        assert!(matches!(res, CloseResult::ClosedLast));
        assert!(state.tabs.is_empty());
        assert_eq!(state.active_tab, 0);
    }

    #[test]
    fn tabs_switching_nonexistent_id_and_cycling() {
        let mut state = AppState::new();
        let id1 = open_dummy(&mut state, None);
        let id2 = open_dummy(&mut state, None);

        assert_eq!(state.switch_tab_by_id(9999), None);
        assert_eq!(state.active().map(|t| t.id), Some(id2));

        assert_eq!(state.switch_tab_by_id(id1), Some(0));
        assert_eq!(state.next_tab(), 1);
        assert_eq!(state.next_tab(), 0);
        assert_eq!(state.prev_tab(), 1);
        assert!(!state.switch_tab_index(10));
        assert!(state.switch_tab_index(0));
    }
}
