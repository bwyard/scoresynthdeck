# Modules

A module is something of its own that hooks on to a side of the deck, such as a theremin or a plate to strum.
Anybody may build one. Nothing of this is built or tried yet, so the numbers can still change.

## The place for it
One on the left side and one on the right, both the same. In the design `everything` the theremin and the strum plate are
built in, and only the one on the right is there. The place is the same in all designs, so a module fits each of them. All sizes are in `ui/src/device/plan.ts`.

| What | Size |
|---|---|
| Socket | USB-C, its middle 113 mm from the back edge and 23 mm below the front |
| Holding it | Two M3 screws into brass nuts, 18 mm to each side of the socket |
| Left side | From 82 mm to 182 mm from the back edge. Further back are the SD card and the headphones |
| Right side | From the back edge to 154 mm. Closer to the player is the button for on and off |

The screws carry the module, so that nothing pulls on the plug. A module can also lie beside the deck, with a cable.

## How it talks to the deck
- As a USB MIDI device (class compliant). Then it also works on a computer without the deck, and the deck needs no
  code for it
- Notes are notes. Sliding between notes is pitch bend. Anything else that moves is a control change
- It takes its power from the socket. At most 500 mA at 5 V, not measured yet
- Sound of its own goes to `Line in` with a cable

## A theremin
[OpenTheremin V4](https://github.com/GaudiLabs/OpenThereminV4) is the first to try. It is a real one, with two antennas.

- It has USB-C and a sound output, so it can be played through `Line in` as it is
- It has [MIDI with pitch bend](https://www.gaudi.ch/OpenTheremin/index.php/opentheremin-v4/midi-interface), in
  another version of its program. That goes over a serial port at 115200 baud, and not as USB MIDI. So the deck or
  a small chip has to translate it. This is not made
- Its licence is GPL-3.0. It stays a device of its own with its own program, and none of its code or drawings is
  used here
- Its makers have [a case for it](https://www.gaudi.ch/OpenTheremin/index.php/opentheremin-v4/housing). Not found yet: the
  size of its board, how much power it needs, and how close it can be to the screen and the battery. Try that
  with a cable before a case is made for it

## Other modules that could be made
Ideas, none of them made. Most only need a small board such as a Pico and a few parts, because they speak USB MIDI. **The app can
already give their pedals, sliders and knobs a job**, on the page MIDI knobs and pedals in Settings. A new kind of job is
one line in `crates/deck-controls/src/action.rs`. It does not understand bending notes, breath, or knobs without an end yet.

| Module | What it is for | Work |
|---|---|---|
| Pedals | Sockets for 4 to 6 pedals, or a board with foot switches: record, play, next part, hold, fade | Small |
| Strum plate | Strum chords with a finger | Small |
| Sliders | 8 sliders and mute buttons, one for each layer | Small |
| Ribbon | Slide a finger to bend notes, as on old synths | Small |
| Full size MIDI | In, through and out with the large round plug, for older synths | Small |
| Vinyl | Play a record into the deck and sample it. RCA sockets, a ground screw and a phono preamp. Its sound goes to `Line in` with a cable, so the app needs nothing new. See below | Medium |
| Breath | Blow to make a note swell | Medium |
| Drum triggers | Sockets for drum pads, or sensors to stick on anything that can be hit | Medium |
| More pads | 8 x 8 lit pads, to start parts and loops | Medium |
| Jog wheel | Scratch and bend, as a DJ does | Medium |
| Soft keys | Keys that feel how hard each finger presses and where it slides | Large |
| Modular synths | Voltages in and out | Large |
| Theremin | See above | Large |

- The deck has two places, so a module for the table is better with a cable. Pedals always are: they lie on the floor
- A hub makes more than two possible, as long as all of them together stay below the power of the socket
- More sound inputs or outputs are not a module yet. The app uses one sound device at a time

## Vinyl
A record player gives a very soft sound with little bass and much treble. A phono preamp makes it loud enough and puts
that right (the RIAA curve). That is all the module has to do. It takes its power from the socket.

- Hum is the hard part: the preamp must sit away from the converters for power and the screen, and the ground wire of the
  record player needs its own screw
- For the usual kind of needle, moving magnet. The other kind, moving coil, is softer still and not planned
- A record player with a preamp inside does not need the module. It goes into `Line in` as it is
- Scratching samples with a record is another idea. It needs a special record and a program that reads it
