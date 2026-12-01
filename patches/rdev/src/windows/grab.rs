use crate::rdev::{Event, EventType, GrabError};
use crate::windows::common::{convert, set_key_hook, set_mouse_hook, HookError, HOOK, KEYBOARD};
use std::ptr::null_mut;
use std::time::SystemTime;
use winapi::um::winuser::{CallNextHookEx, GetMessageA, HC_ACTION};

// WH_KEYBOARD_LL and WH_MOUSE_LL callbacks are dispatched on the thread
// that installed the hook, which is also the thread running GetMessageA below.
// Keep the callback thread-local: the hook never needs cross-thread access, and
// this avoids aliasing a mutable global from an OS callback.
std::thread_local! {
    static GLOBAL_CALLBACK: std::cell::RefCell<Option<Box<dyn FnMut(Event) -> Option<Event>>>> =
        std::cell::RefCell::new(None);
}

unsafe extern "system" fn raw_callback(code: i32, param: usize, lpdata: isize) -> isize {
    if code == HC_ACTION {
        let opt = convert(param, lpdata);
        if let Some(event_type) = opt {
            let name = match &event_type {
                EventType::KeyPress(_key) => match (*KEYBOARD).lock() {
                    Ok(mut keyboard) => keyboard.get_name(lpdata),
                    Err(_) => None,
                },
                _ => None,
            };
            let event = Event {
                event_type,
                time: SystemTime::now(),
                name,
            };
            let should_block = GLOBAL_CALLBACK.with(|global| {
                let Ok(mut slot) = global.try_borrow_mut() else {
                    // A re-entrant hook must not panic across the FFI boundary.
                    return false;
                };
                match slot.as_mut() {
                    Some(callback) => callback(event).is_none(),
                    None => false,
                }
            });
            if should_block {
                // https://stackoverflow.com/questions/42756284/blocking-windows-mouse-click-using-setwindowshookex
                // https://android.developreference.com/article/14560004/Blocking+windows+mouse+click+using+SetWindowsHookEx()
                // https://cboard.cprogramming.com/windows-programming/99678-setwindowshookex-wm_keyboard_ll.html
                // let _result = HOOK.with(|hook| CallNextHookEx(hook.get(), code, param, lpdata));
                return 1;
            }
        }
    }
    CallNextHookEx(HOOK, code, param, lpdata)
}
impl From<HookError> for GrabError {
    fn from(error: HookError) -> Self {
        match error {
            HookError::Mouse(code) => GrabError::MouseHookError(code),
            HookError::Key(code) => GrabError::KeyHookError(code),
        }
    }
}

pub fn grab<T>(callback: T) -> Result<(), GrabError>
where
    T: FnMut(Event) -> Option<Event> + 'static,
{
    GLOBAL_CALLBACK.with(|global| {
        *global.borrow_mut() = Some(Box::new(callback));
    });

    unsafe {
        set_key_hook(raw_callback)?;
        set_mouse_hook(raw_callback)?;

        GetMessageA(null_mut(), null_mut(), 0, 0);
    }
    Ok(())
}
