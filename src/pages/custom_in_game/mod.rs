mod activity;
mod avatar;
mod cards;
mod friends;
mod games;
mod home;
mod marketplace;
mod section;
mod sidebar;

use crate::backend::roblox_web;
use crate::components::custom_ui::path_icon::Icon;
use crate::components::custom_ui::units::Units;
use crate::components::custom_ui::{follow_while_alive, icon_button, label, while_shown};
use crate::state::AppState;
use adw::prelude::*;
use gtk::glib;
use std::cell::RefCell;
use std::time::Duration;

pub const UNITS: Units = Units(1.5);

type WindowButton = (Icon, &'static str, fn(&gtk::Window));

const PEOPLE_REFRESH: Duration = Duration::from_secs(45);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Games,
    Marketplace,
    Avatar,
    Friends,
    Activity,
}

impl Page {
    const ALL: [Self; 6] = [
        Self::Home,
        Self::Games,
        Self::Marketplace,
        Self::Avatar,
        Self::Friends,
        Self::Activity,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::Home => "Home",
            Self::Games => "Games",
            Self::Marketplace => "Marketplace",
            Self::Avatar => "Avatar",
            Self::Friends => "Friends",
            Self::Activity => "Activity",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Home => Icon::Home,
            Self::Games => Icon::Games,
            Self::Marketplace => Icon::Tag,
            Self::Avatar => Icon::Avatar,
            Self::Friends => Icon::Friends,
            Self::Activity => Icon::Activity,
        }
    }

    fn content(self, state: &AppState) -> gtk::Widget {
        match self {
            Self::Home => home::home(state),
            Self::Games => games::games(state),
            Self::Marketplace => marketplace::marketplace(state),
            Self::Avatar => avatar::avatar(state),
            Self::Friends => friends::friends(state),
            Self::Activity => activity::activity(state),
        }
    }

    pub fn shown_in(state: &AppState) -> Self {
        let name = state.custom_ui_page();
        Self::ALL
            .into_iter()
            .find(|page| page.title() == name)
            .unwrap_or(Self::Home)
    }

    fn show(self, state: &AppState) {
        state.set_custom_ui_page(self.title());
    }
}

pub fn custom_in_game(state: &AppState) -> gtk::Widget {
    let title = label("", "page-title");
    title.set_hexpand(true);
    let bar = gtk::Box::builder().css_classes(["title-bar"]).build();
    bar.append(&title);
    let size = icon_button(Icon::Grid, UNITS.px(10.0), "Change the card size", "window");
    size.connect_clicked(glib::clone!(
        #[strong]
        state,
        move |_| state.set_custom_ui_large_cards(!state.custom_ui_large_cards())
    ));
    bar.append(&size);
    let window_buttons: [WindowButton; 3] = [
        (Icon::Minimize, "Minimize", |window| window.minimize()),
        (Icon::Maximize, "Maximize", |window| {
            window.set_maximized(!window.is_maximized())
        }),
        (Icon::Close, "Close", |window| window.close()),
    ];
    for (icon, tooltip, act) in window_buttons {
        let button = icon_button(icon, UNITS.px(10.0), tooltip, "window");
        button.connect_clicked(move |button| {
            if let Some(window) = button.root().and_downcast::<gtk::Window>() {
                act(&window);
            }
        });
        bar.append(&button);
    }

    let pages = gtk::Stack::builder()
        .transition_type(gtk::StackTransitionType::Crossfade)
        .transition_duration(140)
        .vexpand(true)
        .hexpand(true)
        .build();
    let main = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .hexpand(true)
        .css_classes(["main"])
        .build();
    main.append(&gtk::WindowHandle::builder().child(&bar).build());
    main.append(&pages);

    let window = gtk::Box::builder().css_classes(["in-game"]).build();
    window.append(&sidebar::sidebar(state));
    window.append(&main);

    follow_while_alive(
        &pages,
        state,
        &["custom-ui-page"],
        glib::clone!(
            #[weak]
            title,
            move |pages, state| {
                let page = Page::shown_in(state);
                title.set_label(page.title());
                if pages.child_by_name(page.title()).is_none() {
                    pages.add_named(&page.content(state), Some(page.title()));
                }
                pages.set_visible_child_name(page.title());
            }
        ),
    );
    while_shown(
        &window,
        PEOPLE_REFRESH,
        glib::clone!(
            #[strong]
            state,
            move || roblox_web::refresh_people(&state)
        ),
    );
    window.upcast()
}

fn scrolling(content: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(content)
        .vexpand(true)
        .hexpand(true)
        .build()
}

fn column() -> gtk::Box {
    gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .css_classes(["column"])
        .build()
}

fn search_entry(hint: &str, search: impl Fn(&str) + 'static) -> gtk::SearchEntry {
    let entry = gtk::SearchEntry::builder()
        .placeholder_text(hint)
        .search_delay(450)
        .css_classes(["search"])
        .build();
    let searched = RefCell::new(String::new());
    entry.connect_search_changed(move |entry| {
        let text = entry.text().trim().to_owned();
        if searched.replace(text.clone()) != text {
            search(&text);
        }
    });
    entry
}

fn tab_strip(names: &[&'static str], choose: impl Fn(usize) + 'static) -> gtk::ScrolledWindow {
    let tabs = gtk::Box::builder().css_classes(["tabs"]).build();
    let choose = std::rc::Rc::new(choose);
    let mut first_tab: Option<gtk::ToggleButton> = None;
    for (position, name) in names.iter().enumerate() {
        let tab = gtk::ToggleButton::builder()
            .label(*name)
            .css_classes(["tab"])
            .build();
        match &first_tab {
            Some(first_tab) => tab.set_group(Some(first_tab)),
            None => {
                tab.set_active(true);
                first_tab = Some(tab.clone());
            }
        }
        let choose = choose.clone();
        tab.connect_toggled(move |tab| {
            if tab.is_active() {
                choose(position);
            }
        });
        tabs.append(&tab);
    }
    gtk::ScrolledWindow::builder()
        .vscrollbar_policy(gtk::PolicyType::Never)
        .hscrollbar_policy(gtk::PolicyType::External)
        .child(&tabs)
        .css_classes(["tab-strip"])
        .build()
}
