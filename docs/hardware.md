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

"See the real deck" in the computer app also shows the deck with a larger screen, to compare. Those two are in
`ui/src/device/decks.ts`. Which size it gets is not decided.

| Screen | Outside, mm | Lights up, mm | Case, cm |
|---|---|---|---|
| 5 inch, Waveshare DSI LCD (D) | 126.9 x 70.7 | 110.3 x 62.3 | 22 x 14 |
| 7 inch, [Raspberry Pi Touch Display 2](https://pip-assets.raspberrypi.com/categories/1083-raspberry-pi-touch-display-2/documents/RP-009106-MM-8-touch-display-2-product-brief.pdf) | 189.3 x 120.2 | 154.6 x 86.9 | 28.2 x 19 |
| 8 inch, [Waveshare DSI LCD (C)](https://www.waveshare.com/8inch-dsi-lcd-c.htm) | 194 x 119 | 172.8 x 108.2 | 28.7 x 18.8 |

- Keys, pads, knobs and buttons keep their size and order. The case grows by as much as the screen does. The knobs
  stand further apart, so that each stays under its words, and the piano stays in the middle
- The 8 inch screen is 16:10 and the picture is 16:9, so it stays black above and below
- Not certain: where the 7 inch screen lights up within its outside (taken as the middle), and how deep the 8 inch
  one is (13 mm is a guess)
- Only the front was laid out for 7 and 8 inch. Whether everything fits inside was not checked

## Not decided or not done
- Battery, charging, turning off safely, cooling
- A slot for an SD card with songs, and USB-C to a computer
- Whether a Pi 4 is fast enough for the sound and the window
- Recording from a microphone on the real deck. The app can do it, and it needs an audio board with a microphone.
  It starts with a button on the screen, or with a real button that you give that job
- Recording from a cable
- Own USB numbers. The firmware uses test numbers
