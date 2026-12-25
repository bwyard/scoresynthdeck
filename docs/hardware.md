# Hardware

Nothing is built or bought yet. The firmware works on a simulated Pico (`firmware/panel/simulate`), but has
never run on a real one.

## How it fits together
```
keys, pads, knobs, buttons -> Pico --USB (MIDI)--> Pi 4 -> audio board -> headphones, speaker
                                                    |
                                                    +----> 5" touch screen
```
The Pi sees the Pico as a MIDI keyboard called "Synth Deck Panel". The same program therefore runs on a
PC with any MIDI keyboard, and the panel also works as a keyboard for other music programs.

## Pico pins
48 switches in 6 rows of 8, each with a diode (for example 1N4148) from the column to the row, with
the stripe towards the row. The diodes let any number of keys be held at once.

| Pins | What |
|---|---|
| GP0 to GP5 | Rows, pulled low one at a time |
| GP6 to GP13 | Columns |
| GP14/15, 16/17, 18/19, 20/21, 26/27 | The two contacts of knobs 1 to 5. The middle contact goes to ground |
| GP22 | Data for 16 pad lights (WS2812) |
| GP28 | Free |

Switches count along the rows, row 0 first: 25 keys, 16 pads, then Play, Record, Click, Undo, Sounds,
Octave down, Octave up. Knob 5 is the volume.

## Pi 4 pins
| Pins | Used by |
|---|---|
| GPIO 2, 3 | Audio board control, battery board |
| GPIO 18 to 21 | Audio board sound |
| GPIO 17 | Button on the audio board |
| Screen connector (DSI) | Screen and touch. Its power comes from the 5 V pins |
| USB | Pico |

No two parts need the same pin on paper. The audio board and the screen's power cable both use the pin
header, so the header has to be passed through. Sources:
[audio board](https://github.com/MiczFlor/RPi-Jukebox-RFID/wiki/Sound_Card_WM8960_Hi-Fi_HAT),
[screen](https://www.raspberrypi.com/documentation/accessories/touch-display-2.html),
[battery](https://www.tindie.com/products/pisugar/pisugar3-plus-battery-for-raspberry-pi-3b3b4b).

## Cards and sockets
Wanted on the outside of the case: a slot for an SD card with songs, and USB-C.
- **SD card for songs:** the Pi's own microSD slot holds the system and stays inside. The songs need a slot of
  their own, for example a small USB card reader inside the case. Not chosen yet.
- **USB-C for charging:** the battery board's socket, brought to the outside.
- **USB-C to a computer**, for songs and for playing it as a keyboard: see below. It can't simply share the
  charging socket.
- The app can already save to any folder (`SYNTH_DECK_FOLDER`). Noticing a card is not written yet.

## Size
22 by 16 cm, and about 5 cm thick with the parts as planned: pads, battery, Pi and audio board lie on top
of each other on the right. Without the battery there, about 3.8 cm. Nothing overlaps, but most sizes are
guesses until the parts are here.

## Open questions
- **Memory:** the app used about 200 MB on Ubuntu, so a 1 GB Pi may be enough.
- **Speed:** 24 notes of the heaviest sound took 13.3% of one core of a Ryzen 7 3700X. The song and what is
  played by hand now use a core each, which brought that down to 7.6%, with exactly the same sound.
  Is a Pi 4 fast enough for the sound and the window together? Only a real one can tell. If the
  window is too slow, the sound and the screen can be split.
- **Battery:** sellers say 3 A for the PiSugar 3 Plus, another source says 2.4 A. Measure what the Pi,
  screen and speaker really use.
- **Being a keyboard for a computer:** either the Pico's USB goes to a socket of its own with a switch, or
  the Pi passes the notes on through its USB-C port. The second needs the Pi to be
  [powered through its pins](https://pip-assets.raspberrypi.com/categories/685-app-notes-guides-whitepapers/documents/RP-009276-WP-1-Using%20OTG%20mode%20on%20Raspberry%20Pi%20SBCs.pdf).
  Neither is built.
- **Pad lights:** they want 5 V data and the Pico gives 3.3 V. This often works, but may need a level shifter.
- **How hard a key is pressed:** simple switches can't tell, so every note is equally loud.
- **USB numbers:** the firmware uses test numbers. A deck for sale needs its own.
- **Not written yet:** starting by itself when turned on, turning off safely, showing the battery, and
  recording from a microphone or cable.
