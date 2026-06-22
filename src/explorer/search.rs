use std::time::Instant;

use super::SchemaExplorer;

impl SchemaExplorer {
    pub fn apply_search(&mut self) {
        if self.search_query.is_empty() {
            self.flat_view = self.all_flat_nodes.clone();
            self.search_active = false;
        } else {
            let query = self.search_query.to_lowercase();
            self.flat_view = self
                .all_flat_nodes
                .iter()
                .filter(|node| node.name.to_lowercase().contains(&query))
                .cloned()
                .collect();
            self.search_active = true;
        }
        if self.selected_idx >= self.flat_view.len() && !self.flat_view.is_empty() {
            self.selected_idx = self.flat_view.len() - 1;
        }
        if self.flat_view.is_empty() {
            self.selected_idx = 0;
        }
    }

    pub fn push_search_char(&mut self, c: char) {
        let now = Instant::now();
        if self.last_key_time.elapsed() > std::time::Duration::from_secs(1) {
            self.search_query.clear();
        }
        self.last_key_time = now;
        self.search_query.push(c);
        self.apply_search();
    }

    pub fn pop_search_char(&mut self) {
        self.search_query.pop();
        self.apply_search();
    }

    pub fn clear_search(&mut self) {
        self.search_query.clear();
        self.apply_search();
    }
}
