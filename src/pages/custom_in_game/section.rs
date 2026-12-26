use crate::backend::roblox_web;
use crate::components::custom_ui::{clear, message};
use adw::prelude::*;
use gtk::glib;
use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone)]
pub struct Section {
    pub content: gtk::Box,
    turn: Rc<Cell<u32>>,
}

impl Section {
    pub fn new() -> Self {
        Self {
            content: super::column(),
            turn: Rc::default(),
        }
    }

    pub fn show(&self, widget: &impl IsA<gtk::Widget>) {
        self.turn.set(self.turn.get().wrapping_add(1));
        clear(&self.content);
        self.content.append(widget);
    }

    pub fn fill<T: Send + 'static>(
        &self,
        question: impl FnOnce() -> anyhow::Result<T> + Send + 'static,
        show: impl FnOnce(&gtk::Box, T) + 'static,
    ) {
        self.show(&loading());
        let turn = self.turn.get();
        let section = self.clone();
        roblox_web::ask(question, move |answer| {
            if section.turn.get() != turn {
                return;
            }
            clear(&section.content);
            match answer {
                Ok(answer) => show(&section.content, answer),
                Err(error) => section.content.append(&message(&format!("{error:#}"))),
            }
        });
    }
}

fn loading() -> adw::Spinner {
    glib::Object::builder()
        .property("width-request", 32)
        .property("height-request", 32)
        .property("vexpand", true)
        .property("valign", gtk::Align::Center)
        .property("halign", gtk::Align::Center)
        .build()
}
