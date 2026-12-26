use super::background::run_quietly;
use gtk::gio;
use gtk::prelude::*;
use std::cell::RefCell;

const SERVICE: &str = "net.hadess.PowerProfiles";
const OBJECT: &str = "/net/hadess/PowerProfiles";
const FASTEST_PROFILE: &str = "performance";
const LONGEST_WAIT_MS: i32 = 2000;

struct Hold {
    system_bus: gio::DBusConnection,
    cookie: u32,
}

impl Hold {
    fn start() -> anyhow::Result<Self> {
        let system_bus = gio::bus_get_sync(gio::BusType::System, gio::Cancellable::NONE)?;
        let reply = call(
            &system_bus,
            "HoldProfile",
            &(FASTEST_PROFILE, "Playing Roblox", crate::APP_ID).to_variant(),
        )?;
        let (cookie,) = reply
            .get::<(u32,)>()
            .ok_or_else(|| anyhow::anyhow!("Unexpected reply from {SERVICE}"))?;
        Ok(Self { system_bus, cookie })
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        self.system_bus.call(
            Some(SERVICE),
            OBJECT,
            SERVICE,
            "ReleaseProfile",
            Some(&(self.cookie,).to_variant()),
            None,
            gio::DBusCallFlags::NONE,
            LONGEST_WAIT_MS,
            gio::Cancellable::NONE,
            |_| {},
        );
    }
}

fn call(
    system_bus: &gio::DBusConnection,
    method: &str,
    arguments: &gtk::glib::Variant,
) -> Result<gtk::glib::Variant, gtk::glib::Error> {
    system_bus.call_sync(
        Some(SERVICE),
        OBJECT,
        SERVICE,
        method,
        Some(arguments),
        None,
        gio::DBusCallFlags::NONE,
        LONGEST_WAIT_MS,
        gio::Cancellable::NONE,
    )
}

#[derive(Default)]
enum Request {
    #[default]
    None,
    Waiting,
    Held(#[allow(dead_code)] Hold),
}

thread_local! {
    static CURRENT: RefCell<Request> = RefCell::default();
}

pub fn hold_fastest() {
    CURRENT.replace(Request::Waiting);
    run_quietly(Hold::start, |hold| match hold {
        Ok(hold) => CURRENT.with_borrow_mut(|current| {
            if matches!(current, Request::Waiting) {
                *current = Request::Held(hold);
            }
        }),
        Err(error) => eprintln!("Keeping the current power profile: {error:#}"),
    });
}

pub fn release() {
    CURRENT.take();
}
