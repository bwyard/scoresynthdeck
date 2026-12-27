# Hardware

The plan for the real deck. Nothing is built. The firmware has only run on a simulated Pico
(`firmware/panel/simulate`).

```
keys, pads, knobs, buttons -> Pico --USB (MIDI)--> Pi 5 -> audio board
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
The plan is a deck with the 8 inch screen. There are three designs of it. `modules` is the favourite now:

| Design | Size, mm | What is different |
|---|---|---|
| `separate` | 287 x 188 x 40 | A socket for a microphone and one for an instrument |
| `modules` | 296 x 188 x 43 | One combo socket, a stereo line input, XLR outputs and one for an amp. A theremin and a plate to strum hook on |
| `everything` | 328 x 188 x 43 | The same, with the theremin and the plate built in, two sockets for pedals and a second power board |

The rubber feet add 5 mm. All sizes are written down once, as code:

| File in `ui/src/device` | What |
|---|---|
| `measurements.ts` | Every key, pad, knob and button, each marked `known` (from the maker) or `guess` |
| `decks.ts` | The screens, the deck around each of them, and the sliders |
| `plan.ts` | How any 8 inch deck is built: sockets, screws, speakers, air and modules |
| `designs.ts` | What is different in each of the three |

Everything else is made from it, and nothing is drawn by hand:

- `pnpm case` writes to `case/out`: the model for OpenSCAD, drawings with all measurements, and the front at its real
  size to print. It also says when two parts want the same place
- `bun case/make.ts <picture of the screen.png> [folder] [design]` then makes the two halves as STL files (OpenSCAD) and the pictures
  (Blender). `OPENSCAD` and `BLENDER` say where those programs are. It prints the SHA-256 of the solids, which are the same every time

| Screen | Outside, mm | Lights up, mm | Case, cm |
|---|---|---|---|
| **8 inch, [Waveshare DSI LCD (C)](https://www.waveshare.com/8inch-dsi-lcd-c.htm)** | 194 x 119 | 172.8 x 108.2 | 28.7 x 18.8 |
| 7 inch, [Raspberry Pi Touch Display 2](https://pip-assets.raspberrypi.com/categories/1083-raspberry-pi-touch-display-2/documents/RP-009106-MM-8-touch-display-2-product-brief.pdf) | 189.3 x 120.2 | 154.6 x 86.9 | 28.2 x 19 |
| 5 inch, [Waveshare DSI LCD (D)](https://www.waveshare.com/5inch-dsi-lcd-d.htm) | 126.9 x 70.7 | 110.3 x 62.3 | 22 x 14 |

The other two are only there to compare, in "See the real deck" in the computer app.

The 8 inch one has larger pads (14.5 mm, 13 on the others) and white keys (14 x 17 mm, 12.5 x 15 on the others).
Its black keys are wider, so that they fill their row.

## Sockets
What each one is for, and what other instruments have, is in [ports.md](ports.md).

These are the ones of `separate`.

| Where | What |
|---|---|
| Back edge | Mic in: XLR. Line in (stereo), Out left, Out right, Pedal 1, Pedal 2: 6.35 mm. MIDI in and out: 3.5 mm. USB, Computer, Power: USB-C |
| Front edge | Headphones 1, for on a table |
| Left side | SD card, Headphones 2 (on a lap, or for a second person), a [module](modules.md) |
| Right side | A [module](modules.md), on and off |

- `modules` and `everything` have one [combo socket](https://www.neutrik.com/en/product/ncj6fi-s) for a microphone or an
  instrument, 2.5 mm lower than the others because it is higher than an XLR. A second microphone is only needed to record
  two at once. Line in is stereo
- They have left and right on XLR for a sound system, and one 6.35 mm output for an amp, with left and right together. An amp
  for instruments has one input, and it takes only that plug. All are balanced. Some mixers send 48 V back into the
  cable, so the XLR ones need protection against that
- `modules` has one socket for pedals. It is a stereo one, so two pedals go in with a splitter. `everything` has two sockets.
  More pedals need a [module](modules.md)
- `everything` has two sockets for antennas that screw off, and only the module socket on the right. The antenna sockets need
  plastic around them, so that they do not touch the metal case. The kind of thread is not chosen
- All sockets are wired by hand to their boards, so none of them has to sit where a board is
- The outputs are 6.35 mm, balanced: an amp takes that plug as it is. A sound system (XLR) or a DJ mixer (RCA) needs
  only another cable. A DJ controller goes to `USB`, as any MIDI device
- Only the round body of an XLR socket goes through the wall, its plate stays outside. So it fits under the screen
- Effect pedals, such as a delay, go between an output and the amp
- A studio microphone needs 48 V. Whether the audio board gives that is one of the things to choose it by
- A Pi 5 has four USB sockets. The SSD has one to itself (USB 3). A small hub on another one is for the Pico,
  the card reader, `USB` and the two modules. `Computer` is its USB-C socket, so its power
  has to come in another way
- The audio board is not chosen, see below

## Power
On paper, in watts. Nothing is measured. "Known" is from the maker or published measurements, the rest is our guess.

| Part | While playing | At most | |
|---|---|---|---|
| Raspberry Pi 5 | 5 | [10.1](https://www.raspberrypi.com/news/reducing-raspberry-pis-carbon-footprint-with-the-right-low-power-modes/) | a guess while playing. The most is known, with a fan |
| Screen, [520 mA](https://waveshare.com/wiki/8inch_DSI_LCD_(C)) | 2.6 | 2.6 | known |
| SSD (SATA, not NVMe) | 0.7 | 4.5 | guess |
| Audio boards and headphones | 1.3 | 1.6 | [guess](audio-board.md#power-and-heat) |
| Microphone and its 48 V | 0.6 | 1.3 | guess |
| Speakers | 0.5 | 3 | guess |
| 16 pad lights | 0.5 | 4.8 | 60 mA each at full white |
| Pico, hub, card reader | 0.5 | 1 | guess |
| **The deck alone** | **11.7** | **28.9** | |
| Two modules | 1 | 5 | the limit we give them |
| A controller on `USB` | 0.5 | 2.5 | the limit of a USB 2 socket |
| **With all of them** | **13.2** | **36.4** | |

- A board such as the [UPS HAT (E)](https://www.waveshare.com/wiki/UPS_HAT_(E)) gives 5 V and 6 A, so 30 W. All at their most
  at once is over that. The firmware keeps the pad lights below 1.5 W, which makes it 33 W. **That is still over it**, so a second
  supply is needed, or a stronger board
- `everything` has room for a second power board: a converter that gives the lights, the speakers and the hub their own
  5 V, straight from the battery. With 5 V and 4 A more that is about 50 W in all, and the lights need no limit. Not chosen,
  and first to find out: how much the protection of the battery lets through, and how warm it gets
- All USB sockets of a Pi 5 together give [1.6 A](https://github.com/raspberrypi/documentation/blob/master/documentation/asciidoc/computers/raspberry-pi/power-supplies.adoc) (8 W), and only 0.6 A when it does not know its supply can give 5 A. That
  is a setting (`usb_max_current_enable`), and the SSD needs it. So the hub gets its power from the charging board, not from the Pi
- An NVMe SSD can take 9 W while writing. A SATA one is enough: the USB of the Pi is the slower part
- Four 21700 cells hold 72 Wh, about 61 Wh after losses: about 5 hours alone, 4.5 with everything plugged in, 1.5 at the
  most it can take
- That board charges with up to 40 W. Playing takes about 15 W of that, the rest fills the battery. So it can stay
  plugged in for as long as wanted, with a USB-C charger of 45 W or more

## Audio board
It needs a microphone input, a stereo line input, two balanced outputs and headphones. Nothing is bought or tried.

| Board | Good | Bad |
|---|---|---|
| [HiFiBerry DAC+ ADC Stage](https://www.hifiberry.com/shop/0-development-kits/stage-devkit/) | 48 V for microphones, balanced in and out, headphones, made to be built into something | Sold to makers of devices only, without help. About 170 to 180 dollars |
| [HiFiBerry Studio DAC/ADC XLR](https://www.hifiberry.com/docs/data-sheets/datasheet-studio-dac-adc/) | Balanced in and out, in the shops | No 48 V. Its sockets are on the board and it is 25 mm high |
| [Pisound Micro](https://blokas.io/pisound-micro/docs/detailed-specs/) | 56 x 65 mm, everything on pins, MIDI in and out, 12 inputs for sliders, 69 euros | Sold out on 2026-12-26. No 48 V |

The [Zynthian](https://blog.zynthian.org/2021/05/zynadac-v1-0-an-open-hardware-soundcard-for-zynthian/), also an instrument with a Pi, has its
own board with the chips PCM5242 (out) and PCM1863 (in). We want a board of our own from the start. A bought one is only to compare it with. The first of
the three is not one of those, because it is not sold to us.

What ours must do, and what is still to decide, is in [audio-board.md](audio-board.md). It is three small boards on the
sound pins of a Pi 5, and they need about three times the room there is now.

## Songs and samples
An M.2 SSD, such as one of 1 TB, on the USB 3 of the Pi. The Pi can also start from it. It is changed by opening the
five screws. The SD card is only to bring songs in and out. How much power the SSD takes is not measured, so the time on
the battery will be less than without it.

## Sliders
| Slider | What it does |
|---|---|
| Group 1, Group 2 | How loud all sounds in that group are |
| Fade | From one group to the other |
| Volume | How loud everything is. It is there instead of knob 5 |

They need analog inputs. The Pico has three, so four sliders need a small extra chip. The firmware does not read them yet.

## Case and heat
The case is aluminium, and all of it is the heat sink. A block of metal and a soft thermal pad join the chip of the Pi to
the bottom. Together the parts make about 12 to 15 W on paper, more than a third of it in the Pi, and more while charging.

- Rubber feet of 5 mm let air below it. The slots at the back stay, for when it lies on a lap
- The battery has insulation below it and needs its own temperature sensor. Charging has to stop when it gets warm
- Before the Pi slows itself down (at about 80 °C) the deck dims the screen, pauses charging and says so
- A small fan is only the backup. It is off, starts only when that was not enough, and never while the microphone records
- No board may touch the case: each one stands on spacers
- Metal keeps out Wi-Fi and Bluetooth. If they are wanted, the antenna has to come out
- The model is right for a first case of printed plastic, to see whether all parts fit. For aluminium, the workshop will
  want changes: bends or milling, threads cut in the metal, round inner corners

Nothing of this is made or tested. The first test: a Pi, the screen and a plate of aluminium in a closed box, with the
heaviest song for an hour, writing down the temperatures.

## Not decided or not done
- Battery and charging. There is room for four 21700 cells, on paper about 5 hours. Plugged in for long use
- Which of the three designs. `modules` is the favourite
- Room for an audio board of our own. There is a place of 65 x 56.5 mm, and it needs [about three times that](audio-board.md)
- The theremin inside `everything`: which board, how large it really is, and whether the antennas work this close to
  a metal case. A theremin feels everything metal near it. Try that before the case is made
- Turning off safely
- Most sizes inside are guesses until the real parts are here
- The case is longer than many 3D printers can print in one piece
- The places of the sockets on the Pi. The drawings still show a Pi 4, on a Pi 5 some of them are elsewhere
- Whether a Pi 5 is fast enough for the sound and the window
- Recording from a microphone on the real deck. The app can do it, and it needs an audio board with a microphone.
  It starts with a button on the screen, or with a real button that you give that job
- Recording from a cable, a foot pedal, MIDI out and surround sound
- Own USB numbers. The firmware uses test numbers
