use super::bound_rows::named_choice_row;
use crate::localization::tr;
use crate::state::AppState;
use adw::prelude::*;

pub fn language_row(state: &AppState) -> adw::ComboRow {
    let row = named_choice_row(
        state,
        "language",
        "available-languages",
        tr("Language"),
        None,
    );
    row.set_subtitle(tr("Changes the next time XylarBlox starts"));
    row
}
