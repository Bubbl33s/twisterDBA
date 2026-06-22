use ratatui::{Frame, layout::Rect};

use crate::state::{ConnectForm, DialogStep};
use crate::theme::Theme;

mod field;
mod step1;
mod step2;

pub(super) use field::render_editable_field;
pub(super) use step1::{render_engine_list, render_profile_list_vertical, render_step1};
pub(super) use step2::{render_step2, render_step2_fields};

pub fn render_connect_dialog(
    f: &mut Frame,
    area: Rect,
    form: &ConnectForm,
    profiles: &[crate::config::ConnectionProfile],
    theme: &Theme,
) {
    match form.step {
        DialogStep::SelectType => render_step1(f, area, form, profiles, theme),
        DialogStep::EnterDetails => render_step2(f, area, form, theme),
    }
}
