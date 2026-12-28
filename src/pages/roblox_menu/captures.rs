use super::{UNITS, column, scrolling};
use crate::backend;
use crate::components::custom_ui::{clear, message, say};
use crate::localization::{tr, tr_format, translatable};
use crate::state::AppState;
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use std::path::{Path, PathBuf};

const NOTHING_CAPTURED: &str = translatable(
    "No captures yet. In a game, take one with Roblox's own capture button and it shows up here.",
);
const COLUMNS: u32 = 3;

pub fn captures(state: &AppState) -> gtk::Widget {
    let content = column();
    content.connect_map(glib::clone!(
        #[strong]
        state,
        move |content| show_captures(content, backend::newest_captures(&state))
    ));
    scrolling(&content).upcast()
}

fn show_captures(content: &gtk::Box, captures: Vec<PathBuf>) {
    clear(content);
    if captures.is_empty() {
        content.append(&message(tr(NOTHING_CAPTURED)));
        return;
    }
    let grid = gtk::FlowBox::builder()
        .homogeneous(true)
        .selection_mode(gtk::SelectionMode::None)
        .min_children_per_line(COLUMNS)
        .max_children_per_line(COLUMNS)
        .column_spacing(UNITS.px(8.0) as u32)
        .row_spacing(UNITS.px(8.0) as u32)
        .build();
    for capture in captures {
        grid.append(&capture_button(&capture));
    }
    content.append(&grid);
}

fn capture_button(capture: &Path) -> gtk::Button {
    let picture = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Cover)
        .height_request(UNITS.px(110.0))
        .can_shrink(true)
        .build();
    let file = gio::File::for_path(capture);
    let decoded = capture.to_owned();
    backend::roblox_web::ask(
        move || Ok(gdk::Texture::from_filename(decoded)?),
        glib::clone!(
            #[weak]
            picture,
            move |texture| match texture {
                Ok(texture) => picture.set_paintable(Some(&texture)),
                Err(error) => eprintln!("Couldn't show a capture: {error:#}"),
            }
        ),
    );
    let button = gtk::Button::builder()
        .child(&picture)
        .overflow(gtk::Overflow::Hidden)
        .tooltip_text(tr("Open this capture"))
        .css_classes(["capture"])
        .build();
    button.connect_clicked(move |button| {
        let window = button.root().and_downcast::<gtk::Window>();
        let button = button.clone();
        gtk::FileLauncher::new(Some(&file)).launch(
            window.as_ref(),
            gio::Cancellable::NONE,
            move |opened| {
                if let Err(error) = opened {
                    say(
                        &button,
                        &tr_format!("The capture couldn't be opened: {error}", error = error),
                    );
                }
            },
        );
    });
    button
}
