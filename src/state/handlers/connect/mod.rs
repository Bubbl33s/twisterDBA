use crossterm::event::KeyEvent;

use crate::state::{AppState, DialogStep, Mode};

mod step1;
mod step2;

impl AppState {
    pub(crate) fn handle_connect_dialog_key(&mut self, key: KeyEvent) {
        if let Mode::ConnectDialog { form } = &mut self.mode {
            match form.step {
                DialogStep::SelectType => self.handle_step1_key(key),
                DialogStep::EnterDetails => self.handle_step2_key(key),
            }
        }
    }
}
