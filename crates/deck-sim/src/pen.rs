//! The pressure of a pen on Linux. There the web view passes a pen on as a mouse, without its pressure
//! and without saying which end is down. GTK knows both, so they are read there.

use crate::app::Window;
use gtk::gdk::{AxisUse, Event, InputSource};
use gtk::glib::Propagation;
use gtk::prelude::{DeviceExt, WidgetExt};
use std::cell::Cell;
use tauri::{Manager, WebviewWindow};

/// How hard a pen presses, and whether it is its eraser. Nothing for a mouse or a finger.
type Pen = Option<(f64, bool)>;

fn pen_in(event: &Event) -> Pen {
    let is_eraser = match event.source_device()?.source() {
        InputSource::Pen => false,
        InputSource::Eraser => true,
        _ => return None,
    };
    Some((event.axis(AxisUse::Pressure)?, is_eraser))
}

/// Whether the event is from something that points, so that it says which one is used now.
fn is_pointing(event: &Event) -> bool {
    event.coords().is_some()
}

/// Tells the window about the pen from now on, just before the web view gets the same movement.
pub fn follow(window: &WebviewWindow) -> tauri::Result<()> {
    let teller = window.app_handle().clone();
    window.with_webview(move |view| {
        let last = Cell::new(None);
        view.inner().connect_event(move |_, event| {
            if is_pointing(event) {
                let pen = pen_in(event);
                if last.replace(pen) != pen {
                    teller.tell("pen", pen);
                }
            }
            Propagation::Proceed
        });
    })
}
