//! The pressure of a pen on Linux. There the web view passes a pen on as a mouse, without its pressure
//! and without saying which end is down. GTK knows both, so they are read there.

#[cfg(target_os = "linux")]
pub use from_gtk::follow;

/// How hard a pen presses, and whether it is its eraser. Nothing for a mouse or a finger.
type Pen = Option<(f64, bool)>;

/// What somebody points with.
#[derive(Clone, Copy)]
enum Pointer {
    Tip,
    Eraser,
    Other,
}

/// The pen after an event. Not every event says what made it, and a pen does not tell its pressure when
/// it enters the window, scrolls or taps twice. Then nothing is new.
fn pen_after(last: Pen, pointer: Option<Pointer>, pressure: Option<f64>) -> Pen {
    let is_eraser = match pointer {
        Some(Pointer::Tip) => false,
        Some(Pointer::Eraser) => true,
        Some(Pointer::Other) => return None,
        None => return last,
    };
    pressure.map(|pressure| (pressure, is_eraser)).or(last)
}

#[cfg(target_os = "linux")]
mod from_gtk {
    use super::{Pointer, pen_after};
    use crate::app::Window;
    use gtk::gdk::{AxisUse, Event, InputSource};
    use gtk::glib::Propagation;
    use gtk::prelude::{DeviceExt, WidgetExt};
    use std::cell::Cell;
    use tauri::{Manager, WebviewWindow};

    fn pointer_of(event: &Event) -> Option<Pointer> {
        Some(match event.source_device()?.source() {
            InputSource::Pen => Pointer::Tip,
            InputSource::Eraser => Pointer::Eraser,
            _ => Pointer::Other,
        })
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
                    let pressure = event.axis(AxisUse::Pressure);
                    let pen = pen_after(last.get(), pointer_of(event), pressure);
                    if last.replace(pen) != pen {
                        teller.tell("pen", pen);
                    }
                }
                Propagation::Proceed
            });
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRESSED: Pen = Some((0.6, false));

    #[test]
    fn a_pen_tells_how_hard_it_presses_and_which_end_is_down() {
        let tip = pen_after(None, Some(Pointer::Tip), Some(0.6));
        assert_eq!(tip, PRESSED);
        let eraser = pen_after(tip, Some(Pointer::Eraser), Some(0.2));
        assert_eq!(eraser, Some((0.2, true)));
        assert_eq!(
            pen_after(eraser, Some(Pointer::Tip), Some(0.0)),
            Some((0.0, false))
        );
    }

    #[test]
    fn a_mouse_or_a_finger_puts_the_pen_away() {
        for pressure in [None, Some(1.0)] {
            assert_eq!(pen_after(PRESSED, Some(Pointer::Other), pressure), None);
        }
    }

    #[test]
    fn an_event_that_says_nothing_about_the_pen_changes_nothing() {
        for last in [None, PRESSED] {
            assert_eq!(pen_after(last, Some(Pointer::Tip), None), last);
            assert_eq!(pen_after(last, Some(Pointer::Eraser), None), last);
            assert_eq!(pen_after(last, None, None), last);
        }
    }
}
