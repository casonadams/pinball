//! Window listeners live only as long as their owning NSH component.
use nsh_core::prelude::cleanup;
use web_sys::{
    Event,
    wasm_bindgen::{JsCast, closure::Closure},
};

pub(super) fn listen(names: &'static [&'static str], handle: impl Fn(Event) + 'static) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let listener = Closure::<dyn Fn(Event)>::new(handle);
    for name in names {
        let _ = window.add_event_listener_with_callback_and_bool(
            name,
            listener.as_ref().unchecked_ref(),
            true,
        );
    }
    cleanup(move || {
        for name in names {
            let _ = window.remove_event_listener_with_callback_and_bool(
                name,
                listener.as_ref().unchecked_ref(),
                true,
            );
        }
    });
}
