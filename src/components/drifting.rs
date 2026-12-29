use crate::state::AppState;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{glib, graphene};
use std::cell::{Cell, OnceCell};

const ROOM_TO_DRIFT: f32 = 0.06;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Drifting {
        pub(super) content: OnceCell<gtk::Widget>,
        pub(super) position: Cell<f64>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Drifting {
        const NAME: &'static str = "XylarBloxDrifting";
        type Type = super::Drifting;
        type ParentType = gtk::Widget;

        fn class_init(class: &mut Self::Class) {
            class.set_layout_manager_type::<gtk::BinLayout>();
        }
    }

    impl ObjectImpl for Drifting {
        fn dispose(&self) {
            if let Some(content) = self.content.get() {
                content.unparent();
            }
        }
    }

    impl WidgetImpl for Drifting {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let Some(content) = self.content.get() else {
                return;
            };
            let (width, height) = (self.obj().width() as f32, self.obj().height() as f32);
            snapshot.translate(&graphene::Point::new(
                -(self.position.get() as f32) * ROOM_TO_DRIFT * width,
                -ROOM_TO_DRIFT * height / 2.0,
            ));
            snapshot.scale(1.0 + ROOM_TO_DRIFT, 1.0 + ROOM_TO_DRIFT);
            self.obj().snapshot_child(content, snapshot);
        }
    }
}

glib::wrapper! {
    pub struct Drifting(ObjectSubclass<imp::Drifting>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

pub fn drifting_with_the_pages(content: &impl IsA<gtk::Widget>, state: &AppState) -> Drifting {
    let drifting: Drifting = glib::Object::builder()
        .property("overflow", gtk::Overflow::Hidden)
        .property("can-target", false)
        .build();
    content.set_parent(&drifting);
    drifting
        .imp()
        .content
        .set(content.clone().upcast())
        .expect("the content is set only here");
    state.follow_properties(
        &["page-position"],
        glib::clone!(
            #[weak]
            drifting,
            move |state| {
                drifting.imp().position.set(state.page_position());
                drifting.queue_draw();
            }
        ),
    );
    drifting
}
