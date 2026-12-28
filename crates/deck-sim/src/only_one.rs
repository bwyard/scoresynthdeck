//! Only one copy of the app may use a folder. Two would write over each other's song.

use std::fs::{File, OpenOptions, TryLockError, create_dir_all};
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};
use tauri::http::Response;
use tauri::http::header::CONTENT_TYPE;
use tauri::{Builder, Context, Url, WebviewUrl, WebviewWindowBuilder};

const FILE: &str = "open.lock";
/// One that was closed a moment ago still writes its song down.
pub const PATIENCE: Duration = Duration::from_secs(3);
const LOOK_EVERY: Duration = Duration::from_millis(50);

const PAGE: &str = include_str!("only_one.html");
const SCHEME: &str = "note";

/// Another copy of the app has the folder.
#[derive(Debug, PartialEq, Eq)]
pub struct OpenAlready;

/// Keeps every other copy of the app away from this folder, for as long as the file is held. The system lets go of
/// it, also after a crash. Where a folder can't be kept like this, there is no file and the app opens all the same.
pub fn hold(folder: &Path, patience: Duration) -> Result<Option<File>, OpenAlready> {
    let since = Instant::now();
    let Ok(file) = file_in(folder) else {
        return Ok(None);
    };
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(Some(file)),
            Err(TryLockError::Error(_)) => return Ok(None),
            Err(TryLockError::WouldBlock) if since.elapsed() < patience => sleep(LOOK_EVERY),
            Err(TryLockError::WouldBlock) => return Err(OpenAlready),
        }
    }
}

fn file_in(folder: &Path) -> std::io::Result<File> {
    create_dir_all(folder)?;
    let mut how = OpenOptions::new();
    how.write(true).create(true).truncate(false);
    how.open(folder.join(FILE))
}

/// Opens only a small window that says so.
pub fn say_so(mut context: Context) -> tauri::Result<()> {
    context.config_mut().app.windows.clear();
    let page = Url::parse(&format!("{SCHEME}://localhost/")).map_err(tauri::Error::InvalidUrl)?;
    Builder::default()
        .register_uri_scheme_protocol(SCHEME, |_, _| {
            let page = Response::builder().header(CONTENT_TYPE, "text/html; charset=utf-8");
            page.body(PAGE.as_bytes()).unwrap_or_default()
        })
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "note", WebviewUrl::CustomProtocol(page))
                .title("Synth Deck")
                .inner_size(480.0, 240.0)
                .center()
                .build()?;
            Ok(())
        })
        .run(context)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_free(folder: &Path) -> bool {
        matches!(hold(folder, Duration::ZERO), Ok(Some(_)))
    }

    #[test]
    fn a_folder_is_for_one_copy_at_a_time() {
        let place = tempfile::tempdir().unwrap();
        let folder = place.path().join("not made yet");
        let first = hold(&folder, Duration::ZERO).unwrap();
        assert!(first.is_some());
        assert_eq!(hold(&folder, Duration::ZERO).unwrap_err(), OpenAlready);
        assert!(is_free(&place.path().join("another one")));
        drop(first);
        assert!(is_free(&folder));
    }

    #[test]
    fn what_a_crash_left_behind_keeps_nobody_out() {
        let place = tempfile::tempdir().unwrap();
        std::fs::write(place.path().join(FILE), "left behind").unwrap();
        assert!(is_free(place.path()));
    }

    #[test]
    fn one_that_is_just_closing_is_waited_for() {
        let place = tempfile::tempdir().unwrap();
        let closing = hold(place.path(), Duration::ZERO).unwrap();
        let folder = place.path().to_owned();
        let next = std::thread::spawn(move || hold(&folder, Duration::from_secs(20)));
        sleep(LOOK_EVERY * 2);
        drop(closing);
        assert!(next.join().unwrap().unwrap().is_some());
    }

    #[test]
    fn a_folder_that_can_not_be_kept_does_not_keep_the_app_from_opening() {
        let place = tempfile::tempdir().unwrap();
        let folder = place.path().join("songs");
        std::fs::write(&folder, "in the way").unwrap();
        assert!(hold(&folder, Duration::ZERO).unwrap().is_none());
    }
}
