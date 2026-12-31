use crate::app::{App, Window, locked};
use deck_core::{Heard, Order, Song};
use deck_recorder::Recorder;
use serde::Serialize;
use serde_json::Value;
use std::sync::{Arc, Mutex};

pub type Told = Vec<(String, Value)>;

#[derive(Clone)]
pub struct Nobody;

impl Window for Nobody {
    fn tell(&self, _: &str, _: impl Serialize + Clone) {}
}

#[derive(Clone, Default)]
pub struct Notebook(Arc<Mutex<Told>>);

impl Notebook {
    pub fn told(&self) -> Told {
        locked(&self.0).clone()
    }
}

impl Window for Notebook {
    fn tell(&self, what: &str, details: impl Serialize + Clone) {
        let mut details = serde_json::to_value(details).unwrap();
        if what == "control" {
            let at = details.as_object_mut().unwrap().remove("at");
            assert!(at.is_some_and(|at| at.as_u64() > Some(1_700_000_000_000)));
        }
        locked(&self.0).push((what.to_owned(), details));
    }
}

pub fn told(app: &App) -> Told {
    let window = Notebook::default();
    app.pass_on(&window);
    window.told()
}

pub fn told_after(app: &App, happened: impl IntoIterator<Item = Heard>) -> Told {
    for what in happened {
        app.wires.heard.force_push(what);
    }
    told(app)
}

pub fn names(told: &[(String, Value)]) -> Vec<&str> {
    told.iter().map(|(what, _)| what.as_str()).collect()
}

pub fn orders(app: &App) -> Vec<Order> {
    std::iter::from_fn(|| app.wires.orders.pop()).collect()
}

pub fn song_of(app: &App) -> Song {
    app.look(Recorder::to_save)
}
