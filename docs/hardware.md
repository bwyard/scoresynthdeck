# Hardware

The plan for the real deck. Nothing is built. The firmware has only run on a simulated Pico
(`firmware/panel/simulate`).

```
keys, pads, knobs, buttons -> Pico --USB (MIDI)--> Pi 4 -> audio board
                                                    |
                                                    +----> 8" touch screen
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
The plan is the deck with the 8 inch screen: 287 x 188 x 38 mm. It is written down once, as code:

| File in `ui/src/device` | What |
|---|---|
| `measurements.ts` | Every key, pad, knob and button, each marked `known` (from the maker) or `guess` |
| `decks.ts` | The screens, the deck around each of them, and the sliders |
| `plan.ts` | Inside the 8 inch one: sockets, parts, screws, speakers, air and modules |

Everything else is made from it, and nothing is drawn by hand:

- `pnpm case` writes to `case/out`: the model for OpenSCAD, drawings with all measurements, and the front at its real
  size to print. It also says when two parts want the same place
- `bun case/make.ts <picture of the screen.png>` then makes the two halves as STL files (OpenSCAD) and the pictures
  (Blender). `OPENSCAD` and `BLENDER` say where those programs are. It prints the SHA-256 of every file

| Screen | Outside, mm | Lights up, mm | Case, cm |
|---|---|---|---|
| **8 inch, [Waveshare DSI LCD (C)](https://www.waveshare.com/8inch-dsi-lcd-c.htm)** | 194 x 119 | 172.8 x 108.2 | 28.7 x 18.8 |
| 7 inch, [Raspberry Pi Touch Display 2](https://pip-assets.raspberrypi.com/categories/1083-raspberry-pi-touch-display-2/documents/RP-009106-MM-8-touch-display-2-product-brief.pdf) | 189.3 x 120.2 | 154.6 x 86.9 | 28.2 x 19 |
| 5 inch, [Waveshare DSI LCD (D)](https://www.waveshare.com/5inch-dsi-lcd-d.htm) | 126.9 x 70.7 | 110.3 x 62.3 | 22 x 14 |

The other two are only there to compare, in "See the real deck" in the computer app.

## Sockets
| Where | What |
|---|---|
| Back edge | Mic in, Line in (stereo), Out left, Out right, Pedal: 6.35 mm. MIDI in and out: 3.5 mm. USB, Computer, Power: USB-C. On and off |
| Left side | SD card, headphones, a [module](modules.md) |
| Right side | A [module](modules.md) |

- A socket for an XLR plug is about 31 mm high and does not fit under the screen. A microphone that needs 48 V goes
  through its own box on `USB`
- A Pi 4 has four USB sockets: for the Pico, `USB` and the two modules. `Computer` is its USB-C socket, so its power
  has to come in another way
- The audio board needs a microphone input, two line inputs, two outputs and headphones. Which one is not chosen

## Sliders
| Slider | What it does |
|---|---|
| Group 1, Group 2 | How loud all sounds in that group are |
| Fade | From one group to the other |
| Volume | How loud everything is. It is there instead of knob 5 |

In the app they work on the drawn deck, and as knobs 1 to 3 on the page Groups. Fade is like the one between two
record players: in the middle both groups are at full, and at an end only one is left. There, Volume still does what
knob 5 does: it is for the chosen sound only.

What belongs to a group also has a place: left, both or right. More speakers than two need more outputs than this
sound card has.

They need analog inputs. The Pico has three, so four sliders need a small extra chip. The firmware does not read them yet.

## Heat
No fan, because the microphone would hear it. The chip of the Pi looks down and lies on a metal block and plate in the
bottom, with slots for air below and behind it. Whether that is enough is not tested.

## Not decided or not done
- Battery and charging. There is room for four 21700 cells, on paper about 5 hours. Plugged in for long use
- Turning off safely
- Most sizes inside are guesses until the real parts are here
- The case is longer than many 3D printers can print in one piece
- Whether a Pi 4 is fast enough for the sound and the window
- Recording from a microphone on the real deck. The app can do it, and it needs an audio board with a microphone.
  It starts with a button on the screen, or with a real button that you give that job
- Recording from a cable, a foot pedal, MIDI out and surround sound
- Own USB numbers. The firmware uses test numbers
