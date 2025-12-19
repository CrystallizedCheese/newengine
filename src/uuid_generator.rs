use std::collections::VecDeque;

#[derive(Default)]
pub struct UUIDGenerator {
    next_id: u32,
    free_ids: VecDeque<u32>,
}

impl UUIDGenerator {
    pub fn new() -> Self {
        Self {
            next_id: 0,
            free_ids: VecDeque::new(),
        }
    }

    pub fn generate(&mut self) -> u32 {
        // Reuse an old one if available
        if let Some(id) = self.free_ids.pop_front() {
            return id;
        }

        // Otherwise make a new one
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn free(&mut self, id: u32) {
        self.free_ids.push_back(id);
    }
}
