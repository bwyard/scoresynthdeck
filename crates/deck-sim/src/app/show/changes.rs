use super::next_song::Gone;
use crate::app::news::Window;
use crate::app::saving::Kept;
use crate::app::{App, locked};
use deck_core::{Layer, Order, Sample, Song, Take};
use deck_files::disk::Place;
use deck_recorder::{Keeper, Recorder};
use std::collections::BTreeSet;
use std::sync::Arc;

/// A changed song without the sound that is in files already, because it is in the memory for the whole show.
fn only_notes(mut song: Song, before: &Song) -> Song {
    let known: BTreeSet<u64> = before.takes().map(|take| take.id).collect();
    song.samples = (song.samples.into_iter())
        .map(|sample| Sample {
            wave: Arc::default(),
            ..sample
        })
        .collect();
    song.with_all_layers(|layer| {
        let take = layer.take.map(|take| Take {
            sound: if known.contains(&take.id) {
                Arc::default()
            } else {
                take.sound
            },
            ..take
        });
        Layer { take, ..layer }
    })
}

/// The song as it is now, when it is not as it was before.
fn changed_live(keeper: &Keeper) -> Option<Song> {
    let before = keeper.before_live().filter(|_| keeper.has_live_changes())?;
    Some(only_notes(keeper.recorder().to_save(), &before.to_save()))
}

impl App {
    /// The next song has begun. The one before is as it was saved again, and what was changed in it is kept for the
    /// end of the show.
    pub(in crate::app) fn changed_to(&self, number: u64, window: &impl Window) {
        let mut kept = locked(&self.kept);
        let mut show = locked(&self.show);
        let mut keeper = locked(&self.keeper);
        self.wires.order(Order::Settled(number));
        let begun = show.on.as_mut().and_then(|on| {
            let place = on.sent.iter().position(|sent| sent.number == number)?;
            let sent = on.sent.swap_remove(place);
            on.sent.retain(|other| other.number > number);
            Some((on, sent))
        });
        let Some((on, sent)) = begun else {
            // The show was ended in this moment, so it goes on with the song that is open, from its beginning.
            let song = keeper.lend_as_now();
            let whole = song.is_arranged();
            let is_playing = self.wires.position().is_some();
            self.wires.order(Order::Open(song));
            if is_playing {
                let count_in = false;
                self.wires.order(Order::Run { count_in, whole });
            }
            return;
        };
        let changed = changed_live(&keeper);
        on.changed
            .extend(changed.map(|song| (kept.name.clone(), song)));
        on.at = sent.at;
        on.is_waiting = false;
        on.gone = Gone::of(keeper.recorder().song(), &sent.song);
        let is_last_wish = on.turn == sent.turn;
        keeper.go_on_live(Song::clone(&sent.song));
        // Nothing is written down while somebody plays live.
        *kept = Kept {
            song: Some(keeper.to_keep(None)),
            name: show.names().get(sent.at).cloned(),
            in_file: sent.in_file,
            is_in_the_way: kept.is_in_the_way,
            ..Kept::default()
        };
        drop(keeper);
        locked(&self.trouble).recording = sent.silent;
        show.is_new = true;
        if is_last_wish {
            self.prepare(&mut show, sent.at + 1);
        }
        window.tell("changed", &kept.name);
    }

    /// The song of a show has its samples only in its own file. What is kept from it looks for them beside the songs.
    pub fn keep_samples(&self, place: Place) {
        let name = locked(&self.kept).name.clone();
        if let Some(name) = name {
            deck_files::keep_samples(place, &name, &self.look(Recorder::to_save));
        }
    }

    /// Puts every song that was changed in the show in the list, beside the saved one. Gives what their files lack.
    pub fn keep_show_changes(&self, place: Place) -> deck_files::Result<Option<String>> {
        let mut show = locked(&self.show);
        let Some(on) = &mut show.on else {
            return Ok(None);
        };
        let mut missing = Vec::new();
        while let Some((from, song)) = on.changed.last() {
            missing.push(deck_files::save_beside(place, from.as_deref(), song)?.missing);
            on.changed.pop();
        }
        Ok(deck_files::joined(missing))
    }

    /// How many songs of the show are not as they were saved, with the one that is open.
    pub fn changed_in_show(&self) -> usize {
        let show = locked(&self.show);
        let before = show.on.as_ref().map_or(0, |on| on.changed.len());
        before + usize::from(locked(&self.keeper).has_live_changes())
    }
}
