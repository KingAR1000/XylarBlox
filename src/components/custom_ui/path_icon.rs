use gtk::glib;
use gtk::prelude::*;
use gtk::subclass::prelude::*;

const GRID: f32 = 24.0;
const LINE_WIDTH: f32 = 1.7;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    #[default]
    Home,
    Games,
    Tag,
    Avatar,
    Friends,
    Activity,
    Gear,
    Collapse,
    Grid,
    Robux,
    People,
    GearOutline,
    Camera,
    Flag,
    Question,
    Pawn,
    Headphones,
    Microphone,
    MicrophoneOff,
    Binoculars,
    Report,
    PersonAdded,
    Pending,
    Check,
    Verified,
    Minimize,
    Maximize,
    Close,
    Search,
}

struct Drawing {
    filled: &'static str,
    outlined: &'static str,
}

impl Icon {
    fn drawing(self) -> Drawing {
        let (filled, outlined) = match self {
            Self::Home => (
                "M12 2.5 21.5 10.6V20a1.5 1.5 0 0 1-1.5 1.5H15V15H9v6.5H4A1.5 1.5 0 0 1 2.5 20V10.6Z",
                "",
            ),
            Self::Games => (
                "M7 6.5H17A5.5 5.5 0 0 1 17 17.5H7A5.5 5.5 0 0 1 7 6.5ZM6 9V11H4V13H6V15H8V13H10V11H8V9ZM15 12.2A1.4 1.4 0 1 0 15 15 1.4 1.4 0 0 0 15 12.2ZM18 9A1.4 1.4 0 1 0 18 11.8 1.4 1.4 0 0 0 18 9Z",
                "",
            ),
            Self::Tag => (
                "M3 4.5A1.5 1.5 0 0 1 4.5 3H12L21.3 12.3A1.6 1.6 0 0 1 21.3 14.6L14.6 21.3A1.6 1.6 0 0 1 12.3 21.3L3 12ZM7.5 5.7A1.8 1.8 0 1 0 7.5 9.3 1.8 1.8 0 0 0 7.5 5.7Z",
                "",
            ),
            Self::Avatar => (
                "M9 2H15V7H9ZM4 8H20V14H17V13H16V22H12.7V17H11.3V22H8V13H7V14H4Z",
                "",
            ),
            Self::Friends => (
                "M9 4A4 4 0 1 0 9 12 4 4 0 0 0 9 4ZM1.5 20C1.5 16 4.5 13.8 9 13.8S16.5 16 16.5 20ZM16.5 5A3.3 3.3 0 1 0 16.5 11.6 3.3 3.3 0 0 0 16.5 5ZM18.3 20C18.3 17 17.2 14.9 15.6 13.6 19.8 13.2 22.5 15.6 22.5 20Z",
                "",
            ),
            Self::Activity => ("M3 12H8V21H3ZM9.5 3H14.5V21H9.5ZM16 8H21V21H16Z", ""),
            Self::Gear => (
                "M10 2H14L14.6 4.9 16.7 6.1 19.5 5.2 21.5 8.7 19.3 10.7V13.3L21.5 15.3 19.5 18.8 16.7 17.9 14.6 19.1 14 22H10L9.4 19.1 7.3 17.9 4.5 18.8 2.5 15.3 4.7 13.3V10.7L2.5 8.7 4.5 5.2 7.3 6.1 9.4 4.9ZM12 8.5A3.5 3.5 0 1 0 12 15.5 3.5 3.5 0 0 0 12 8.5Z",
                "",
            ),
            Self::Collapse => ("M3 4H6.5V20H3Z", "M20 6 13.5 12 20 18M13.5 12H15"),
            Self::Grid => (
                "M3 3H11V11H3ZM13 3H21V11H13ZM3 13H11V21H3ZM13 13H21V21H13Z",
                "",
            ),
            Self::Robux => (
                "M9.3 9.3H14.7V14.7H9.3Z",
                "M12 2.3 20.4 7.15V16.85L12 21.7 3.6 16.85V7.15ZM12 5.6 17.5 8.8V15.2L12 18.4 6.5 15.2V8.8Z",
            ),
            Self::People => (
                "",
                "M9 4.2A3.9 3.9 0 1 0 9 12 3.9 3.9 0 0 0 9 4.2ZM2 20C2 16.3 4.8 14.5 9 14.5S16 16.3 16 20ZM15 4.6A3.6 3.6 0 0 1 16.5 11.5M18 14.6C20.7 15.3 22 17.2 22 20H19",
            ),
            Self::GearOutline => (
                "",
                "M10.3 2.5H13.7L14.3 5.1 16.4 6.3 19 5.5 20.7 8.5 18.7 10.3V13.7L20.7 15.5 19 18.5 16.4 17.7 14.3 18.9 13.7 21.5H10.3L9.7 18.9 7.6 17.7 5 18.5 3.3 15.5 5.3 13.7V10.3L3.3 8.5 5 5.5 7.6 6.3 9.7 5.1ZM12 8.8A3.2 3.2 0 1 0 12 15.2 3.2 3.2 0 0 0 12 8.8Z",
            ),
            Self::Camera => (
                "M12 10.8A2.3 2.3 0 1 0 12 15.4 2.3 2.3 0 0 0 12 10.8Z",
                "M3 7.5H7.5L9 4.5H15L16.5 7.5H21V19.5H3Z",
            ),
            Self::Flag => (
                "M11.3 7H12.9V11H11.3ZM11.3 12.3H12.9V13.9H11.3Z",
                "M4 21.5V3.5C9 2 13 5.5 20.5 3.5V16C13 18 9 14.5 4 16",
            ),
            Self::Question => (
                "M11.1 16.2H12.9V18H11.1Z",
                "M12 2.5A9.5 9.5 0 1 0 12 21.5 9.5 9.5 0 0 0 12 2.5ZM9 9.5C9 5.7 15 5.7 15 9.5 15 11.7 12 11.8 12 14.5",
            ),
            Self::Pawn => (
                "M12 2A3.7 3.7 0 1 0 12 9.4 3.7 3.7 0 0 0 12 2ZM9 10.2H15L17.5 19V22H6.5V19Z",
                "",
            ),
            Self::Headphones => (
                "M2.5 13A9.5 9.5 0 0 1 21.5 13V19A2.5 2.5 0 0 1 19 21.5H15.5V13.5H18.7A6.7 6.7 0 0 0 5.3 13.5H8.5V21.5H5A2.5 2.5 0 0 1 2.5 19Z",
                "",
            ),
            Self::Microphone => (
                "M12 2A3.5 3.5 0 0 1 15.5 5.5V11.5A3.5 3.5 0 0 1 8.5 11.5V5.5A3.5 3.5 0 0 1 12 2ZM11 18H13V20.5H16V22H8V20.5H11Z",
                "M5.5 11.5A6.5 6.5 0 0 0 18.5 11.5",
            ),
            Self::MicrophoneOff => (
                "M12 2A3.5 3.5 0 0 1 15.5 5.5V11.5A3.5 3.5 0 0 1 8.5 11.5V5.5A3.5 3.5 0 0 1 12 2ZM11 18H13V20.5H16V22H8V20.5H11Z",
                "M5.5 11.5A6.5 6.5 0 0 0 18.5 11.5M20.5 2.5 3.5 21.5",
            ),
            Self::Binoculars => (
                "M6 3H10V6H14V3H18V6L21.5 14.5V20.5H13.5V13H10.5V20.5H2.5V14.5L6 6ZM5 15V18H8V15ZM16 15V18H19V15Z",
                "",
            ),
            Self::Report => (
                "M3 5.5A2.5 2.5 0 0 1 5.5 3H13L9.5 9.5V14.5H14.5L21 11V18.5A2.5 2.5 0 0 1 18.5 21H5.5A2.5 2.5 0 0 1 3 18.5ZM12 12V10L19 3 21 5 14 12Z",
                "",
            ),
            Self::PersonAdded => (
                "",
                "M9 4.2A3.9 3.9 0 1 0 9 12 3.9 3.9 0 0 0 9 4.2ZM2 20C2 16.3 4.8 14.5 9 14.5S16 16.3 16 20ZM15 4.6A3.6 3.6 0 0 1 16.5 11.5M18 14.6C20.7 15.3 22 17.2 22 20H19",
            ),
            Self::Pending => ("M3 10H7V21H3ZM9 3H13V21H9ZM15 13H19V21H15Z", ""),
            Self::Check => ("", "M6 12.5 10.5 17 18.5 8"),
            Self::Verified => (
                "M7 2.5 21.5 7 17 21.5 2.5 17ZM7.5 12 11 16.2 17.2 9.8 15.8 8.4 11.1 13.3 9 10.7Z",
                "",
            ),
            Self::Minimize => ("", "M5 12H19"),
            Self::Maximize => ("", "M8 5H19V16H8ZM5 8V19H16"),
            Self::Close => ("", "M5.5 5.5 18.5 18.5M18.5 5.5 5.5 18.5"),
            Self::Search => (
                "",
                "M10.5 4A6.5 6.5 0 1 0 10.5 17 6.5 6.5 0 0 0 10.5 4ZM15.5 15.5 21 21",
            ),
        };
        Drawing { filled, outlined }
    }
}

mod imp {
    use super::*;
    use std::cell::Cell;

    #[derive(Default)]
    pub struct PathIcon {
        pub icon: Cell<Icon>,
        pub size: Cell<i32>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PathIcon {
        const NAME: &'static str = "XylarBloxPathIcon";
        type Type = super::PathIcon;
        type ParentType = gtk::Widget;

        fn class_init(class: &mut Self::Class) {
            class.set_css_name("pathicon");
            class.set_accessible_role(gtk::AccessibleRole::Presentation);
        }
    }

    impl ObjectImpl for PathIcon {}

    impl WidgetImpl for PathIcon {
        fn measure(&self, _: gtk::Orientation, _: i32) -> (i32, i32, i32, i32) {
            (self.size.get(), self.size.get(), -1, -1)
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let (width, height) = (widget.width() as f32, widget.height() as f32);
            let scale = width.min(height) / GRID;
            let drawing = self.icon.get().drawing();
            let color = widget.color();
            snapshot.save();
            snapshot.translate(&gtk::graphene::Point::new(
                (width - GRID * scale) / 2.0,
                (height - GRID * scale) / 2.0,
            ));
            snapshot.scale(scale, scale);
            if let Ok(path) = gtk::gsk::Path::parse(drawing.filled)
                && !path.is_empty()
            {
                snapshot.append_fill(&path, gtk::gsk::FillRule::EvenOdd, &color);
            }
            if let Ok(path) = gtk::gsk::Path::parse(drawing.outlined)
                && !path.is_empty()
            {
                let stroke = gtk::gsk::Stroke::new(LINE_WIDTH);
                stroke.set_line_join(gtk::gsk::LineJoin::Round);
                stroke.set_line_cap(gtk::gsk::LineCap::Round);
                snapshot.append_stroke(&path, &stroke, &color);
            }
            snapshot.restore();
        }
    }
}

glib::wrapper! {
    pub struct PathIcon(ObjectSubclass<imp::PathIcon>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl PathIcon {
    pub fn set_icon(&self, icon: Icon) {
        self.imp().icon.set(icon);
        self.queue_draw();
    }
}

pub fn path_icon(icon: Icon, size: i32) -> PathIcon {
    let widget: PathIcon = glib::Object::builder()
        .property("halign", gtk::Align::Center)
        .property("valign", gtk::Align::Center)
        .build();
    widget.imp().size.set(size);
    widget.set_icon(icon);
    widget
}

#[cfg(test)]
mod tests {
    use super::Icon;

    #[test]
    fn every_icon_can_be_drawn() {
        for icon in [
            Icon::Home,
            Icon::Games,
            Icon::Tag,
            Icon::Avatar,
            Icon::Friends,
            Icon::Activity,
            Icon::Gear,
            Icon::Collapse,
            Icon::Grid,
            Icon::Robux,
            Icon::People,
            Icon::GearOutline,
            Icon::Camera,
            Icon::Flag,
            Icon::Question,
            Icon::Pawn,
            Icon::Headphones,
            Icon::Microphone,
            Icon::MicrophoneOff,
            Icon::Binoculars,
            Icon::Report,
            Icon::PersonAdded,
            Icon::Pending,
            Icon::Check,
            Icon::Verified,
            Icon::Minimize,
            Icon::Maximize,
            Icon::Close,
            Icon::Search,
        ] {
            let drawing = icon.drawing();
            for path in [drawing.filled, drawing.outlined] {
                assert!(gtk::gsk::Path::parse(path).is_ok(), "{icon:?}");
            }
            assert!(!(drawing.filled.is_empty() && drawing.outlined.is_empty()));
        }
    }
}
