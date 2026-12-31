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

**Planned, not in the firmware yet:** the scroll knob. It turns without an end and can be pressed. The deck has a slider for the
volume now, so the scroll knob can have the two pins of knob 5. Its press is switch 54 of the 56 there is room for.

A button sends 127 when it goes down and 0 when it is let go, so that the deck knows how long it was held.
The octave buttons only send the new lowest note.

## Sizes
The plan is a deck with the 8 inch screen. There are three designs of it. `modules` is the favourite now:

| Design | Size, mm | What is different |
|---|---|---|
| `separate` | 287 x 188 x 40 | A socket for a microphone and one for an instrument |
| `modules` | 296 x 188 x 51 | Has room for an audio board of our own. One combo socket, a stereo line input, XLR outputs and one for an amp. A theremin and a plate to strum hook on |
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

The other two are only there to compare, in "Try layouts and sizes" in the computer app. The same place has three
layouts of the 8 inch one to try: the chosen one and two others, in `ui/src/device/layouts.ts`.

`modules` has the chosen places for the fixed buttons: Play and Record are larger, Octave + is above Octave −, and a scroll knob is
between the buttons and the arrows. The other two designs have no room for the arrows that far to the right, so they keep the
places from before.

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
- A Pi 4 has four USB sockets. The SSD has one to itself (USB 3). A small hub on another one is for the Pico,
  the card reader, `USB` and the two modules. `Computer` is its USB-C socket, so its power
  has to come in another way
- The audio board is not chosen, see below

## Power
On paper, in watts. Nothing is measured. "Known" is from the maker or published measurements, the rest is our guess.

| Part | While playing | At most | |
|---|---|---|---|
| Raspberry Pi 4 | 4 | 6.4 | known |
| Screen, [520 mA](https://waveshare.com/wiki/8inch_DSI_LCD_(C)) | 2.6 | 2.6 | known |
| SSD (SATA, not NVMe) | 0.7 | 4.5 | guess |
| Audio board and headphones | 0.5 | 1 | guess |
| 48 V for two microphones | 0.3 | 1 | guess |
| Speakers | 0.5 | 3 | guess |
| 16 pad lights | 0.5 | 4.8 | 60 mA each at full white |
| Pico, hub, card reader | 0.5 | 1 | guess |
| **The deck alone** | **9.6** | **24.3** | |
| Two modules | 1 | 5 | the limit we give them |
| A controller on `USB` | 0.5 | 2.5 | the limit of a USB 2 socket |
| **With all of them** | **11.1** | **31.8** | |

- A board such as the [UPS HAT (E)](https://www.waveshare.com/wiki/UPS_HAT_(E)) gives 5 V and 6 A, so 30 W. All at their most
  at once is over that. The firmware therefore keeps the pad lights below 1.5 W, which makes it 28.5 W. That is close,
  so a stronger board is better if there is one
- `everything` has room for a second power board: a converter that gives the lights, the speakers and the hub their own
  5 V, straight from the battery. With 5 V and 4 A more that is about 50 W in all, and the lights need no limit. Not chosen,
  and first to find out: how much the protection of the battery lets through, and how warm it gets
- All USB sockets of a Pi 4 together give 1.2 A (6 W). So the hub gets its power from the charging board, not from the Pi
- An NVMe SSD can take 9 W while writing. A SATA one is enough: the USB of the Pi is the slower part
- Four 21700 cells hold 72 Wh, about 61 Wh after losses: about 6 hours alone, 5.5 with everything plugged in, 2 at the
  most it can take
- That board charges with up to 40 W. Playing takes about 13 W of that, the rest fills the battery. So it can stay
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

Ours is planned as three small boards, so that a mistake in one does not spoil the others: the converters, the microphone, and
headphones with speakers and MIDI. `modules` has room for all three, and is 8 mm thicker for it. The microphone is the
softest signal, so its board is next to its socket and about 6 cm from the charging board. `separate` and `everything`
are drawn with one bought board, and have no room for the three yet.

Until ours is ready, a sound box on USB with four outputs does the same for the program.

## Songs and samples
An M.2 SSD, such as one of 1 TB, on the USB 3 of the Pi. The Pi can also start from it. It is changed by opening the
five screws. The SD card is only to bring songs in and out. How much power the SSD takes is not measured, so the time on
the battery will be less than without it.

## Sliders
| Slider | What it does |
|---|---|
| Group 1, Group 2 | How loud all sounds in that group are |
| Volume, the long one | How loud the chosen sound is: a pad, the piano, or a layer on Beat grid and in the Mixer |
| Main | How loud everything is that is heard. It is there instead of knob 5 |

In the app they work on the drawn deck. All four are a volume. Whoever chooses another sound has the long slider for that
one. A real slider stays where it was then, so it should only take hold once it passes the volume of that sound.
Fading from one group to the other is still a job that a MIDI device can have.

**Main** comes after the groups, the crossfader, the delay and the reverb, and before the limiter. So it is for all of it,
the click too. At the top it changes nothing. On a computer it is above the pads.

- **It belongs to the deck, not to the song.** A real slider stays where a hand put it. If a song could move the
  volume, the slider would be wrong, and a song could suddenly be loud. The deck keeps it with the choice of speaker
- **The sound file does not follow it.** Somebody who plays softly at night still wants a file at full
- **Undo does not know it**, because it is no change to the song
- **A knob of a MIDI device can turn it**, once somebody gave it that job in Settings. It starts when it passes the
  place of now, so nothing gets loud at once

**Volume** is how loud the chosen pad or the piano is, next to the others. That is saved with the song. It is on
the long slider, or on knob 5. A deck with sliders has no knob 5, so there it is on knob 4 too, on every page where
that does nothing else: the steps of one sound, Sounds and Build, and Main for a sound that needs only three knobs.

What belongs to a group also has a place: left, both or right. The group is chosen in **Mixer**,
**Groups**. No page chooses the place for now. More speakers than two need more outputs than this sound card has.

Group 1, Group 2 and Main move 20 mm (Bourns PTA2043), and Volume moves 45 mm (PTA4543). So the pads have more room above them.
In the other two designs the three still move 30 mm.

They need analog inputs. The Pico has three, so four sliders need a small extra chip. The firmware does not read them yet.

## Case and heat
The case is aluminium, and all of it is the heat sink. A block of metal and a soft thermal pad join the chip of the Pi to
the bottom. Together the parts make about 10 to 13 W on paper, a third of it in the Pi, and more while charging.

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

## Starting, and starting again
The deck starts straight into the app, so its Linux has to start the app, and start it again when it stops. The
app does not do that itself. None of this is made or tried yet. With systemd it would be:

- A service with `Restart=always` and `RestartSec=1`. The song of the last seconds is on the disk, and the app
  opens it by itself
- `StartLimitIntervalSec=60` and `StartLimitBurst=5`, so that it does not go round for ever, and `OnFailure=` with
  something that says on the screen what to do
- To try it: kill the app while a song plays. It has to be there again within seconds, with the song and the volume

## Not decided or not done
- Battery and charging. There is room for four 21700 cells, on paper about 5 hours. Plugged in for long use
- Which of the three designs. `modules` is the favourite
- The real sizes of our own audio boards. The room for them is our guess, with 15 mm for plugs
- The theremin inside `everything`: which board, how large it really is, and whether the antennas work this close to
  a metal case. A theremin feels everything metal near it. Try that before the case is made
- Turning off safely
- Most sizes inside are guesses until the real parts are here
- The case is longer than many 3D printers can print in one piece
- Whether a Pi 4 is fast enough for the sound and the window
- Recording from a microphone on the real deck. The app can do it, and it needs an audio board with a microphone.
  It starts with a button on the screen, or with a real button that you give that job
- Recording from a cable, sockets for foot pedals (a USB one works) and surround sound. The app sends its beat to a USB MIDI
  device, but no notes, and the socket for MIDI out has no program yet
- Own USB numbers. The firmware uses test numbers
