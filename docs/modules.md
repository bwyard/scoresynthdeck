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
