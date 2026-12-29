#![no_std]

use core::ffi::{CStr, c_char, c_void};
use core::sync::atomic::{AtomicPtr, Ordering};

const NEXT_LIBRARY: *mut c_void = -1isize as *mut c_void;
const ENGINE_NAME: &[u8] = b"Cordial";
const TITLE: &CStr = match CStr::from_bytes_with_nul(
    concat!("XylarBlox v", env!("XYLARBLOX_VERSION"), "\0").as_bytes(),
) {
    Ok(title) => title,
    Err(_) => panic!(),
};
const APP_ID: &CStr = c"org.xylarblox.XylarBlox";

#[link(name = "c")]
unsafe extern "C" {
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
    fn abort() -> !;
}

#[panic_handler]
fn stop(_: &core::panic::PanicInfo) -> ! {
    unsafe { abort() }
}

struct Original {
    name: &'static CStr,
    found: AtomicPtr<c_void>,
}

impl Original {
    const fn named(name: &'static CStr) -> Self {
        Self {
            name,
            found: AtomicPtr::new(core::ptr::null_mut()),
        }
    }

    fn address(&self) -> Option<*mut c_void> {
        let mut address = self.found.load(Ordering::Acquire);
        if address.is_null() {
            address = unsafe { dlsym(NEXT_LIBRARY, self.name.as_ptr()) };
            self.found.store(address, Ordering::Release);
        }
        (!address.is_null()).then_some(address)
    }
}

static PRESENT: Original = Original::named(c"gtk_window_present");
static GET_TITLE: Original = Original::named(c"gtk_window_get_title");
static SET_TITLE: Original = Original::named(c"gtk_window_set_title");
static SET_ICON_NAME: Original = Original::named(c"gtk_window_set_icon_name");
static SET_PROGRAM_NAME: Original = Original::named(c"g_set_prgname");

type GetText = unsafe extern "C" fn(*mut c_void) -> *const c_char;
type SetText = unsafe extern "C" fn(*mut c_void, *const c_char);
type OnWindow = unsafe extern "C" fn(*mut c_void);
type SetProgramName = unsafe extern "C" fn(*const c_char);

unsafe fn is_named_after_the_engine(text: *const c_char) -> bool {
    !text.is_null()
        && unsafe { CStr::from_ptr(text) }
            .to_bytes()
            .starts_with(ENGINE_NAME)
}

unsafe fn rename(window: *mut c_void) {
    let (Some(get_title), Some(set_title), Some(set_icon_name)) = (
        GET_TITLE.address(),
        SET_TITLE.address(),
        SET_ICON_NAME.address(),
    ) else {
        return;
    };
    unsafe {
        let get_title: GetText = core::mem::transmute(get_title);
        let set_title: SetText = core::mem::transmute(set_title);
        let set_icon_name: SetText = core::mem::transmute(set_icon_name);
        if is_named_after_the_engine(get_title(window)) {
            set_title(window, TITLE.as_ptr());
            set_icon_name(window, APP_ID.as_ptr());
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn gtk_window_present(window: *mut c_void) {
    unsafe {
        rename(window);
        if let Some(present) = PRESENT.address() {
            let present: OnWindow = core::mem::transmute(present);
            present(window);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn g_set_prgname(name: *const c_char) {
    unsafe {
        if let Some(set_program_name) = SET_PROGRAM_NAME.address() {
            let set_program_name: SetProgramName = core::mem::transmute(set_program_name);
            set_program_name(if is_named_after_the_engine(name) {
                APP_ID.as_ptr()
            } else {
                name
            });
        }
    }
}
