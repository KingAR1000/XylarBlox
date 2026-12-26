use crate::backend;
use crate::components::custom_ui::units::Units;
use crate::pages::custom_in_game::{UNITS, custom_in_game};
use crate::pages::custom_menu::{REFERENCE_HEIGHT, REFERENCE_WIDTH, custom_menu};
use crate::state::AppState;
use adw::prelude::*;
use gtk::{gdk, glib};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const REFERENCE_SCREEN_WIDTH: f64 = 690.0;
const REFERENCE_SCREEN_HEIGHT: f64 = 388.0;
const SMALLEST_SCALE: f64 = 1.35;
const LARGEST_SCALE: f64 = 3.2;
const FALLBACK_SCREEN: (f64, f64) = (1280.0, 720.0);
const IN_GAME_SIZE: (i32, i32) = (1360, 820);
const SMALLEST_IN_GAME_SIZE: (i32, i32) = (760, 480);
const PROPERTIES_THAT_DECIDE_WHAT_IS_OPEN: [&str; 3] =
    ["custom-ui", "custom-ui-menu", "custom-ui-in-game"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interface {
    Menu,
    InGame,
}

impl Interface {
    pub const ALL: [Self; 2] = [Self::Menu, Self::InGame];

    pub fn name(self) -> &'static str {
        match self {
            Self::Menu => "Menu UI",
            Self::InGame => "In-Game UI",
        }
    }

    pub fn option(self) -> &'static str {
        match self {
            Self::Menu => "menu-ui",
            Self::InGame => "in-game-ui",
        }
    }

    pub fn action(self) -> String {
        format!("app.{}", self.option())
    }

    pub fn is_enabled(self, state: &AppState) -> bool {
        state.custom_ui()
            && match self {
                Self::Menu => state.custom_ui_menu(),
                Self::InGame => state.custom_ui_in_game(),
            }
    }
}

pub struct CustomUi {
    app: adw::Application,
    state: AppState,
    styles: gtk::CssProvider,
    fonts_are_registered: Cell<bool>,
    open: RefCell<Vec<(Interface, adw::Window)>>,
    when_closed: Box<dyn Fn()>,
}

impl CustomUi {
    pub fn new(
        app: &adw::Application,
        state: &AppState,
        when_closed: impl Fn() + 'static,
    ) -> Rc<Self> {
        let custom_ui = Rc::new(Self {
            app: app.clone(),
            state: state.clone(),
            styles: gtk::CssProvider::new(),
            fonts_are_registered: Cell::new(false),
            open: RefCell::default(),
            when_closed: Box::new(when_closed),
        });
        for interface in Interface::ALL {
            let action = gtk::gio::SimpleAction::new(interface.option(), None);
            action.connect_activate(glib::clone!(
                #[weak]
                custom_ui,
                move |_, _| custom_ui.toggle(interface)
            ));
            app.add_action(&action);
        }
        state.connect_properties_notify(
            &PROPERTIES_THAT_DECIDE_WHAT_IS_OPEN,
            glib::clone!(
                #[weak]
                custom_ui,
                move |_| custom_ui.close_disabled()
            ),
        );
        custom_ui
    }

    pub fn is_open(&self) -> bool {
        !self.open.borrow().is_empty()
    }

    pub fn toggle(self: &Rc<Self>, interface: Interface) {
        if let Some(window) = self.window_of(interface) {
            window.close();
        } else if interface.is_enabled(&self.state) {
            self.show(interface);
        } else {
            self.state.report_error(&format!(
                "Turn on the {} in Settings → Experimental Features first.",
                interface.name()
            ));
        }
    }

    fn show(self: &Rc<Self>, interface: Interface) {
        let menu_units = menu_units();
        self.use_styles(menu_units);
        let (content, class) = match interface {
            Interface::Menu => (custom_menu(&self.state, menu_units), "custom-menu"),
            Interface::InGame => (custom_in_game(&self.state), "custom-in-game"),
        };
        let toasts = adw::ToastOverlay::new();
        toasts.set_child(Some(&content));
        let window = adw::Window::builder()
            .application(&self.app)
            .title(format!("XylarBlox {}", interface.name()))
            .content(&toasts)
            .css_classes(["custom-ui", class])
            .build();
        match interface {
            Interface::Menu => {
                window.set_default_size(
                    menu_units.px(REFERENCE_WIDTH),
                    menu_units.px(REFERENCE_HEIGHT),
                );
                window.set_resizable(false);
                content.set_size_request(
                    menu_units.px(REFERENCE_WIDTH),
                    menu_units.px(REFERENCE_HEIGHT),
                );
                close_on_escape(&window);
            }
            Interface::InGame => {
                window.set_default_size(IN_GAME_SIZE.0, IN_GAME_SIZE.1);
                window.set_size_request(SMALLEST_IN_GAME_SIZE.0, SMALLEST_IN_GAME_SIZE.1);
            }
        }
        window.connect_close_request(glib::clone!(
            #[weak(rename_to = custom_ui)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |window| {
                custom_ui.forget(window);
                glib::Propagation::Proceed
            }
        ));
        self.open.borrow_mut().push((interface, window.clone()));
        window.present();
    }

    fn forget(self: &Rc<Self>, window: &adw::Window) {
        self.open.borrow_mut().retain(|(_, open)| open != window);
        let custom_ui = self.clone();
        glib::idle_add_local_once(move || (custom_ui.when_closed)());
    }

    fn window_of(&self, interface: Interface) -> Option<adw::Window> {
        self.open
            .borrow()
            .iter()
            .find(|(open, _)| *open == interface)
            .map(|(_, window)| window.clone())
    }

    fn close_disabled(&self) {
        for interface in Interface::ALL {
            if !interface.is_enabled(&self.state)
                && let Some(window) = self.window_of(interface)
            {
                window.close();
            }
        }
    }

    fn use_styles(&self, menu_units: Units) {
        let mut css = include_str!("styles/custom_ui.css").to_owned();
        css.push_str(&menu_units.css(include_str!("styles/custom_menu.css")));
        css.push_str(&UNITS.css(include_str!("styles/custom_in_game.css")));
        self.styles.load_from_string(&css);
        if self.fonts_are_registered.replace(true) {
            return;
        }
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                &self.styles,
                gtk::STYLE_PROVIDER_PRIORITY_USER + 1,
            );
        }
        let font_map = pangocairo::FontMap::default();
        for font in backend::roblox_font_files() {
            if let Err(error) = pango::prelude::FontMapExt::add_font_file(&font_map, &font) {
                eprintln!("Couldn't use Roblox's font {}: {error}", font.display());
            }
        }
    }
}

fn close_on_escape(window: &adw::Window) {
    let keys = gtk::EventControllerKey::new();
    keys.connect_key_pressed(glib::clone!(
        #[weak]
        window,
        #[upgrade_or]
        glib::Propagation::Proceed,
        move |_, key, _, _| {
            if key == gdk::Key::Escape {
                window.close();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        }
    ));
    window.add_controller(keys);
}

fn menu_units() -> Units {
    let (width, height) = gdk::Display::default()
        .and_then(|display| display.monitors().item(0))
        .and_downcast::<gdk::Monitor>()
        .map(|monitor| monitor.geometry())
        .map_or(FALLBACK_SCREEN, |screen| {
            (f64::from(screen.width()), f64::from(screen.height()))
        });
    menu_units_on(width, height)
}

fn menu_units_on(width: f64, height: f64) -> Units {
    let scale = (width / REFERENCE_SCREEN_WIDTH).min(height / REFERENCE_SCREEN_HEIGHT);
    Units(scale.clamp(SMALLEST_SCALE, LARGEST_SCALE))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_fits_every_common_screen() {
        for (width, height) in [
            (1280.0, 720.0),
            (1366.0, 768.0),
            (1920.0, 1080.0),
            (1920.0, 1200.0),
            (2560.0, 1440.0),
            (3440.0, 1440.0),
            (3840.0, 2160.0),
            (1080.0, 1920.0),
        ] {
            let units = menu_units_on(width, height);
            assert!(f64::from(units.px(REFERENCE_WIDTH)) <= width);
            assert!(f64::from(units.px(REFERENCE_HEIGHT)) <= height);
        }
    }
}
