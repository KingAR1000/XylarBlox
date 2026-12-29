#![no_std]

use core::ffi::{CStr, c_char, c_int, c_void};
use core::sync::atomic::{AtomicBool, AtomicI32, AtomicPtr, AtomicUsize, Ordering};

const NEXT_LIBRARY: *mut c_void = -1isize as *mut c_void;
const POINTER_INTERFACE: &CStr = c"wl_pointer";
const VERSION_WITH_WHEEL_FRACTIONS: u32 = 8;
const EVENTS_IN_THAT_VERSION: usize = 10;
const MOST_LISTENERS: usize = 8;
const DIRECTIONS: usize = 2;

const AXIS: usize = 4;
const FRAME: usize = 5;
const AXIS_SOURCE: usize = 6;
const AXIS_STOP: usize = 7;
const AXIS_VALUE120: usize = 9;

const WHEEL: u32 = 0;
const FINGER: u32 = 1;
const CONTINUOUS: u32 = 2;

const FIXED_POINT_ONE: i32 = 256;
const WHEEL_CLICK: i32 = 120;
const DISTANCE_OF_A_WHEEL_CLICK: i32 = 10;

type Handler = *mut c_void;
type GetClass = unsafe extern "C" fn(*mut c_void) -> *const c_char;
type GetVersion = unsafe extern "C" fn(*mut c_void) -> u32;
type AddListener = unsafe extern "C" fn(*mut c_void, *mut Handler, *mut c_void) -> c_int;
type OnAxis = unsafe extern "C" fn(*mut c_void, *mut c_void, u32, u32, i32);
type OnFrame = unsafe extern "C" fn(*mut c_void, *mut c_void);
type OnAxisSource = unsafe extern "C" fn(*mut c_void, *mut c_void, u32);
type OnAxisStop = unsafe extern "C" fn(*mut c_void, *mut c_void, u32, u32);
type OnAxisValue120 = unsafe extern "C" fn(*mut c_void, *mut c_void, u32, i32);

#[link(name = "c")]
unsafe extern "C" {
    fn dlsym(library: *mut c_void, name: *const c_char) -> *mut c_void;
    fn abort() -> !;
}

#[panic_handler]
fn stop(_: &core::panic::PanicInfo) -> ! {
    unsafe { abort() }
}

struct Listener {
    is_taken: AtomicBool,
    owner: AtomicUsize,
    original: AtomicPtr<Handler>,
    replaced: [AtomicPtr<c_void>; EVENTS_IN_THAT_VERSION],
    source: AtomicI32,
    distance: [AtomicI32; DIRECTIONS],
}

impl Listener {
    const fn free() -> Self {
        Self {
            is_taken: AtomicBool::new(false),
            owner: AtomicUsize::new(0),
            original: AtomicPtr::new(core::ptr::null_mut()),
            replaced: [const { AtomicPtr::new(core::ptr::null_mut()) }; EVENTS_IN_THAT_VERSION],
            source: AtomicI32::new(WHEEL as i32),
            distance: [const { AtomicI32::new(0) }; DIRECTIONS],
        }
    }

    unsafe fn handler(&self, event: usize) -> Handler {
        unsafe { *self.original.load(Ordering::Acquire).add(event) }
    }

    fn whole_steps(&self, direction: usize) -> i32 {
        let distance = &self.distance[direction];
        let total = distance.load(Ordering::Relaxed);
        let step = DISTANCE_OF_A_WHEEL_CLICK * FIXED_POINT_ONE;
        let steps = (i64::from(total) * i64::from(WHEEL_CLICK) / i64::from(step)) as i32;
        let used = (i64::from(steps) * i64::from(step) / i64::from(WHEEL_CLICK)) as i32;
        distance.store(total.saturating_sub(used), Ordering::Relaxed);
        steps
    }
}

static LISTENERS: [Listener; MOST_LISTENERS] = [const { Listener::free() }; MOST_LISTENERS];

fn listener_of(owner: *mut c_void) -> Option<&'static Listener> {
    LISTENERS.iter().find(|listener| {
        listener.is_taken.load(Ordering::Acquire)
            && listener.owner.load(Ordering::Acquire) == owner as usize
    })
}

unsafe fn is_a_pointer_with_wheel_fractions(proxy: *mut c_void) -> bool {
    unsafe {
        let get_class = dlsym(NEXT_LIBRARY, c"wl_proxy_get_class".as_ptr());
        let get_version = dlsym(NEXT_LIBRARY, c"wl_proxy_get_version".as_ptr());
        if get_class.is_null() || get_version.is_null() {
            return false;
        }
        let get_class: GetClass = core::mem::transmute(get_class);
        let get_version: GetVersion = core::mem::transmute(get_version);
        let class = get_class(proxy);
        !class.is_null()
            && CStr::from_ptr(class) == POINTER_INTERFACE
            && get_version(proxy) == VERSION_WITH_WHEEL_FRACTIONS
    }
}

unsafe fn listener_scrolling_with_fingers(
    original: *mut Handler,
    owner: *mut c_void,
) -> Option<*mut Handler> {
    if let Some(known) = listener_of(owner) {
        return (known.original.load(Ordering::Acquire) == original)
            .then(|| known.replaced.as_ptr().cast_mut().cast());
    }
    let listener = LISTENERS
        .iter()
        .find(|listener| !listener.is_taken.swap(true, Ordering::AcqRel))?;
    for (event, replaced) in listener.replaced.iter().enumerate() {
        let handler = match event {
            AXIS => on_axis as OnAxis as Handler,
            FRAME => on_frame as OnFrame as Handler,
            AXIS_SOURCE => on_axis_source as OnAxisSource as Handler,
            AXIS_STOP => on_axis_stop as OnAxisStop as Handler,
            _ => unsafe { *original.add(event) },
        };
        replaced.store(handler, Ordering::Release);
    }
    listener.original.store(original, Ordering::Release);
    listener.owner.store(owner as usize, Ordering::Release);
    Some(listener.replaced.as_ptr().cast_mut().cast())
}

unsafe extern "C" fn on_axis(
    owner: *mut c_void,
    pointer: *mut c_void,
    time: u32,
    axis: u32,
    distance: i32,
) {
    let Some(listener) = listener_of(owner) else {
        return;
    };
    if let Some(total) = listener.distance.get(axis as usize) {
        total.store(
            total.load(Ordering::Relaxed).saturating_add(distance),
            Ordering::Relaxed,
        );
    }
    unsafe {
        let original: OnAxis = core::mem::transmute(listener.handler(AXIS));
        original(owner, pointer, time, axis, distance);
    }
}

unsafe extern "C" fn on_axis_source(owner: *mut c_void, pointer: *mut c_void, source: u32) {
    let Some(listener) = listener_of(owner) else {
        return;
    };
    listener.source.store(source as i32, Ordering::Relaxed);
    if source != FINGER && source != CONTINUOUS {
        unsafe {
            let original: OnAxisSource = core::mem::transmute(listener.handler(AXIS_SOURCE));
            original(owner, pointer, source);
        }
    }
}

unsafe extern "C" fn on_axis_stop(owner: *mut c_void, pointer: *mut c_void, time: u32, axis: u32) {
    let Some(listener) = listener_of(owner) else {
        return;
    };
    unsafe {
        let original: OnAxisStop = core::mem::transmute(listener.handler(AXIS_STOP));
        original(owner, pointer, time, axis);
    }
}

unsafe extern "C" fn on_frame(owner: *mut c_void, pointer: *mut c_void) {
    let Some(listener) = listener_of(owner) else {
        return;
    };
    let source = listener.source.swap(WHEEL as i32, Ordering::Relaxed) as u32;
    if source == FINGER || source == CONTINUOUS {
        for axis in 0..DIRECTIONS {
            let steps = listener.whole_steps(axis);
            if steps != 0 {
                unsafe {
                    let turn_wheel: OnAxisValue120 =
                        core::mem::transmute(listener.handler(AXIS_VALUE120));
                    turn_wheel(owner, pointer, axis as u32, steps);
                }
            }
        }
    } else {
        for distance in &listener.distance {
            distance.store(0, Ordering::Relaxed);
        }
    }
    unsafe {
        let original: OnFrame = core::mem::transmute(listener.handler(FRAME));
        original(owner, pointer);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn wl_proxy_add_listener(
    proxy: *mut c_void,
    listener: *mut Handler,
    owner: *mut c_void,
) -> c_int {
    unsafe {
        let next = dlsym(NEXT_LIBRARY, c"wl_proxy_add_listener".as_ptr());
        if next.is_null() {
            return -1;
        }
        let add_listener: AddListener = core::mem::transmute(next);
        let replaced = is_a_pointer_with_wheel_fractions(proxy)
            .then(|| listener_scrolling_with_fingers(listener, owner))
            .flatten();
        add_listener(proxy, replaced.unwrap_or(listener), owner)
    }
}
