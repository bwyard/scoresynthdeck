# Hardware

The plan for the real deck. Nothing is built. The firmware has only run on a simulated Pico
(`firmware/panel/simulate`).

```
keys, pads, knobs, buttons -> Pico --USB (MIDI)--> Pi 4 -> audio board
                                                    |
                                                    +----> 5" touch screen
```
The Pico shows up as a MIDI keyboard called "Synth Deck Panel".

## Pico pins
53 switches in 7 rows of 8, each with a diode from the column to the row (stripe towards the row).

| Pins | What |
|---|---|
| GP0 to GP5, GP28 | Rows, pulled low one at a time. GP28 is the last one |
| GP6 to GP13 | Columns |
| GP14/15, 16/17, 18/19, 20/21, 26/27 | The two contacts of knobs 1 to 5. The middle contact goes to ground |
| GP22 | Data for 16 pad lights (WS2812) |

Switches count along the rows, row 0 first: 25 keys, 16 pads, then Play, Record, Click, Undo, Sounds,
Octave down, Octave up, then the arrows Up, Left, OK, Right, Down. Knob 5 is the volume.

## Sizes
All in `ui/src/device/measurements.ts`, each marked `known` (from the maker) or `guess`.
The screen is the [Waveshare 5" DSI LCD (D)](https://www.waveshare.com/5inch-dsi-lcd-d.htm).

## Not decided or not done
- Battery, charging, turning off safely, cooling
- A slot for an SD card with songs, and USB-C to a computer
- Whether a Pi 4 is fast enough for the sound and the window
- Recording from a microphone on the real deck. The app can do it, and it needs an audio board with a microphone.
  It starts with a button on the screen, or with a real button that you give that job
- Recording from a cable
- Own USB numbers. The firmware uses test numbers
