use crate::backend::roblox_web::images;
use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{gdk, glib, graphene};
use std::cell::{Cell, RefCell};

const FADE_IN: &str = "loaded";

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct RemotePicture {
        pub size: Cell<(i32, i32)>,
        pub shows_everything: Cell<bool>,
        pub texture: RefCell<Option<gdk::Texture>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for RemotePicture {
        const NAME: &'static str = "XylarBloxRemotePicture";
        type Type = super::RemotePicture;
        type ParentType = gtk::Widget;

        fn class_init(class: &mut Self::Class) {
            class.set_css_name("remotepicture");
            class.set_accessible_role(gtk::AccessibleRole::Presentation);
        }
    }

    impl ObjectImpl for RemotePicture {}

    impl WidgetImpl for RemotePicture {
        fn measure(&self, orientation: gtk::Orientation, _: i32) -> (i32, i32, i32, i32) {
            let (width, height) = self.size.get();
            let size = match orientation {
                gtk::Orientation::Horizontal => width,
                _ => height,
            };
            (size, size, -1, -1)
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let Some(texture) = self.texture.borrow().clone() else {
                return;
            };
            let (width, height) = (self.obj().width() as f32, self.obj().height() as f32);
            let across = width / texture.width() as f32;
            let down = height / texture.height() as f32;
            let scale = if self.shows_everything.get() {
                across.min(down)
            } else {
                across.max(down)
            };
            let shown_width = texture.width() as f32 * scale;
            let shown_height = texture.height() as f32 * scale;
            let place = graphene::Rect::new(
                (width - shown_width) / 2.0,
                (height - shown_height) / 2.0,
                shown_width,
                shown_height,
            );
            snapshot.append_scaled_texture(&texture, gtk::gsk::ScalingFilter::Trilinear, &place);
        }
    }
}

glib::wrapper! {
    pub struct RemotePicture(ObjectSubclass<imp::RemotePicture>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl RemotePicture {
    pub fn show(&self, url: &str) {
        images::show(
            url,
            glib::clone!(
                #[weak(rename_to = picture)]
                self,
                move |texture| {
                    picture.imp().texture.replace(Some(texture.clone()));
                    picture.add_css_class(FADE_IN);
                    picture.queue_draw();
                }
            ),
        );
    }

    pub fn set_size(&self, width: i32, height: i32) {
        self.imp().size.set((width, height));
        self.queue_resize();
    }

    pub fn show_everything(&self) {
        self.imp().shows_everything.set(true);
    }
}

pub fn remote_picture(url: &str, width: i32, height: i32, class: &str) -> RemotePicture {
    let picture: RemotePicture = glib::Object::builder()
        .property("halign", gtk::Align::Center)
        .property("valign", gtk::Align::Center)
        .property("overflow", gtk::Overflow::Hidden)
        .property("css-classes", ["remote-picture", class].to_value())
        .build();
    picture.set_size(width, height);
    picture.show(url);
    picture
}
