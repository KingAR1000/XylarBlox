use super::person_row::{look_button, row_frame};
use crate::backend::{self, Sound, SoundChange, roblox_web};
use crate::components::custom_ui::path_icon::{Icon, PathIcon, path_icon};
use crate::components::custom_ui::units::Units;
use crate::components::custom_ui::{label, say};
use crate::state::{AppState, Person};
use adw::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const ICON: f64 = 10.5;

type Follower = Box<dyn Fn(Sound)>;

#[derive(Clone)]
pub struct Controls(Rc<Inner>);

struct Inner {
    sound: Cell<Sound>,
    is_showing: Cell<bool>,
    is_changing: Cell<u32>,
    followers: RefCell<Vec<Follower>>,
    content: gtk::Box,
    microphone: gtk::Button,
    microphone_icon: PathIcon,
    percent: gtk::Label,
    slider: gtk::Scale,
}

impl Controls {
    pub fn new(units: Units) -> Self {
        let microphone_icon = path_icon(Icon::Microphone, units.px(ICON));
        let microphone = gtk::Button::builder()
            .child(&microphone_icon)
            .css_classes(["square"])
            .valign(gtk::Align::Center)
            .build();
        let percent = label("", "volume-percent");
        let caption = label("Volume:", "volume-caption");
        caption.set_hexpand(true);
        let captions = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        captions.append(&caption);
        captions.append(&percent);
        let slider = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 5.0);
        slider.add_css_class("volume-slider");
        slider.update_property(&[gtk::accessible::Property::Label("Roblox's volume")]);
        let volume = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .valign(gtk::Align::Center)
            .css_classes(["volume"])
            .build();
        volume.append(&captions);
        volume.append(&slider);
        let content = gtk::Box::builder().css_classes(["controls"]).build();
        content.append(&microphone);
        content.append(&volume);

        let controls = Self(Rc::new(Inner {
            sound: Cell::default(),
            is_showing: Cell::new(false),
            is_changing: Cell::new(0),
            followers: RefCell::default(),
            content,
            microphone,
            microphone_icon,
            percent,
            slider,
        }));
        controls.connect_widgets();
        controls.show(Sound::default());
        controls
    }

    pub fn sound(&self) -> Sound {
        self.0.sound.get()
    }

    pub fn connect_changed(&self, follower: impl Fn(Sound) + 'static) {
        follower(self.sound());
        self.0.followers.borrow_mut().push(Box::new(follower));
    }

    pub fn refresh(&self) {
        let controls = self.clone();
        roblox_web::ask(backend::current_sound, move |sound| {
            if controls.0.is_changing.get() == 0 {
                controls.show(sound.unwrap_or_default());
            }
        });
    }

    pub fn change(&self, change: SoundChange) {
        let controls = self.clone();
        self.0.is_changing.set(self.0.is_changing.get() + 1);
        roblox_web::ask(
            move || backend::change_sound(change),
            move |changed| {
                controls.0.is_changing.set(controls.0.is_changing.get() - 1);
                if let Err(error) = changed {
                    say(&controls.0.content, &format!("{error:#}"));
                }
                controls.refresh();
            },
        );
    }

    fn connect_widgets(&self) {
        let controls = Rc::downgrade(&self.0);
        self.0.slider.connect_value_changed(move |slider| {
            if let Some(controls) = controls.upgrade().map(Self)
                && !controls.0.is_showing.get()
            {
                let percent = slider.value().round() as u32;
                controls.0.percent.set_label(&format!("{percent}%"));
                controls.change(SoundChange::Volume(percent));
            }
        });
        let controls = Rc::downgrade(&self.0);
        self.0.microphone.connect_clicked(move |_| {
            if let Some(controls) = controls.upgrade().map(Self)
                && let Some(is_muted) = controls.sound().microphone_is_muted
            {
                controls.change(SoundChange::MuteMicrophone(!is_muted));
            }
        });
    }

    fn show(&self, sound: Sound) {
        let inner = &self.0;
        inner.sound.set(sound);
        inner.is_showing.set(true);
        let volume = sound.volume_percent.unwrap_or_default();
        inner.slider.set_value(f64::from(volume));
        inner.slider.set_sensitive(sound.volume_percent.is_some());
        inner.percent.set_label(&match sound.volume_percent {
            Some(volume) => format!("{volume}%"),
            None => "–".to_owned(),
        });
        inner.is_showing.set(false);

        let is_muted = sound.microphone_is_muted;
        inner.microphone_icon.set_icon(if is_muted == Some(true) {
            Icon::MicrophoneOff
        } else {
            Icon::Microphone
        });
        inner.microphone.set_sensitive(is_muted.is_some());
        inner.microphone.set_css_classes(if is_muted == Some(true) {
            &["square", "muted"]
        } else {
            &["square"]
        });
        inner.microphone.set_tooltip_text(Some(match is_muted {
            Some(true) => "Turn your microphone back on",
            Some(false) => "Mute your microphone",
            None => "Roblox isn't using your microphone",
        }));
        for follower in inner.followers.borrow().iter() {
            follower(sound);
        }
    }
}

pub fn own_row(state: &AppState, me: &Person, controls: &Controls, units: Units) -> gtk::Overlay {
    let is_known = me.id != 0;
    let shown = if is_known {
        me.clone()
    } else {
        Person {
            display_name: "You".to_owned(),
            ..Person::default()
        }
    };
    let (row, row_controls) = row_frame(&shown, units);
    if let Some(earlier_row) = controls.0.content.parent().and_downcast::<gtk::Box>() {
        earlier_row.remove(&controls.0.content);
    }
    row_controls.append(&controls.0.content);
    if is_known {
        row_controls.append(&look_button(state, me, units));
    }
    row
}
