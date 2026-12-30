use super::*;

#[test]
fn the_sound_file_has_four_loops_that_can_be_heard() -> Result<()> {
    let place = tempfile::tempdir()?;
    save_sound(place.path(), "song-1", beat())?;
    let mut wav = hound::WavReader::open(place.path().join("song-1.wav"))?;
    assert_eq!(wav.spec(), WAV);
    let loop_seconds = 4.8;
    let seconds = f64::from(wav.duration()) / f64::from(WAV.sample_rate);
    assert!(seconds > 4.0 * loop_seconds - 0.1, "{seconds}");
    let loudest = wav
        .samples::<i32>()
        .filter_map(std::result::Result::ok)
        .max();
    assert!(loudest > Some(100_000));
    Ok(())
}

/// What plays is a song and a hand, each with noise of its own.
#[test]
fn a_sound_file_is_the_same_while_something_else_plays() -> Result<()> {
    let named = |name| SOUNDS.iter().position(|sound| sound.name == name);
    let noisy = |name| -> Result<Song> {
        let sound = named(name).ok_or("no such sound")? as u8;
        let mut song = beat().changed(Change::Step {
            part: 1,
            step: 8,
            note: Some(60),
        });
        song.parts = changed(first_parts(), Event::Sound { part: 1, sound }).to_vec();
        Ok(song)
    };
    let place = tempfile::tempdir()?;
    let song = noisy("Wind")?;
    let other = Arc::new(noisy("Rain")?);
    save_sound(place.path(), "alone", song.clone())?;

    let (begun, is_over) = (AtomicBool::new(false), AtomicBool::new(false));
    std::thread::scope(|threads| {
        threads.spawn(|| {
            let mut deck = Deck::new(48_000, other, Alone::default());
            let hand = Event::NoteOn {
                part: 1,
                note: 50,
                velocity: 0.8,
            };
            let run = Order::Run {
                count_in: false,
                whole: false,
            };
            let mut orders = [run, Order::Play(hand)].into_iter();
            while !is_over.load(Ordering::Acquire) {
                deck.fill(&mut [0.0; 480], 1, || orders.next(), |_| {});
                begun.store(true, Ordering::Release);
            }
        });
        while !begun.load(Ordering::Acquire) {
            std::thread::yield_now();
        }
        let went = save_sound(place.path(), "together", song);
        is_over.store(true, Ordering::Release);
        went
    })?;
    let read = |name: &str| std::fs::read(place.path().join(name));
    assert!(read("alone.wav")? == read("together.wav")?, "not the same");
    Ok(())
}

#[test]
fn the_sound_file_has_two_sides_when_something_comes_from_only_one() -> Result<()> {
    let place = tempfile::tempdir()?;
    let source = Source::Beat;
    let output = LEFT;
    save_sound(
        place.path(),
        "song-1",
        beat().changed(Change::Output { source, output }),
    )?;
    save_sound(place.path(), "song-2", beat())?;
    let read = |name: &str| -> Result<(u16, Vec<i32>)> {
        let mut wav = hound::WavReader::open(place.path().join(name))?;
        let sound = wav.samples().collect::<std::result::Result<_, _>>()?;
        Ok((wav.spec().channels, sound))
    };
    let (channels, wide) = read("song-1.wav")?;
    let (one, both) = read("song-2.wav")?;
    assert_eq!((channels, one), (2, 1));
    assert!(wide.iter().step_by(2).eq(both.iter()));
    assert!(wide.iter().skip(1).step_by(2).all(|x| *x == 0));
    Ok(())
}

#[test]
fn a_sound_file_that_can_not_be_made_leaves_the_old_one() -> Result<()> {
    let place = tempfile::tempdir()?;
    save_sound(place.path(), "song-1", beat())?;
    let sound = std::fs::read(place.path().join("song-1.wav"))?;
    std::fs::create_dir(place.path().join("song-1.wav.new"))?;
    assert!(save_sound(place.path(), "song-1", Song::default()).is_err());
    assert_eq!(std::fs::read(place.path().join("song-1.wav"))?, sound);
    Ok(())
}
