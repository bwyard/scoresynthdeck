//! Lives by itself, so that it can move to `prime-tempo`.

/// The tempo in beats per minute of ticks that came at these times, in seconds.
///
/// It is the slope of the straight line that fits all the times best (least squares), so one late tick
/// hardly changes it. The result always lies between the slowest and the fastest step from tick to tick.
///
/// # Math
///   wᵢ = i − (n − 1) / 2, seconds per tick = Σ wᵢ tᵢ / Σ wᵢ², bpm = 60 / (`ticks_per_beat` × seconds per tick)
///
/// Gives nothing for fewer than two ticks, or when time does not go forward.
///
/// ```
/// use deck_clock::ticks_to_bpm;
/// assert_eq!(ticks_to_bpm(&[1.0, 1.5, 2.0], 1.0), Some(120.0));
/// assert_eq!(ticks_to_bpm(&[1.0], 1.0), None);
/// ```
pub fn ticks_to_bpm(times: &[f64], ticks_per_beat: f64) -> Option<f64> {
    let first = times.first()?;
    let middle = (times.len() - 1) as f64 / 2.0;
    let (up, across) = times
        .iter()
        .enumerate()
        .map(|(i, time)| (i as f64 - middle, time - first))
        .fold((0.0, 0.0), |(up, across), (w, time)| {
            (up + w * time, across + w * w)
        });
    let bpm = 60.0 * across / (ticks_per_beat * up);
    (bpm.is_finite() && bpm > 0.0).then_some(bpm)
}
