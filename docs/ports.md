# Ports

What goes in and out of the deck, what each port is for, and what other instruments have. This is the design `modules` in
`ui/src/device/designs.ts`. Nothing of it is built. How loud each may be is in [audio-board.md](audio-board.md).

## Ours

| Port | Plug | In or out | Use |
|---|---|---|---|
| In | Combo: XLR or 6.35 mm | In | A microphone, or a guitar or other instrument |
| Line in | 6.35 mm, stereo | In | A synth, a phone, a DJ mixer |
| XLR left, XLR right | XLR, balanced | Out | A sound system, a mixer, studio speakers |
| Amp | 6.35 mm, stereo | Out | An amp for instruments: left and right together, balanced. Or, switched in the program, left and right for a cable to RCA |
| Headphones 1 and 2 | 3.5 mm, stereo | Out | On a table, and on a lap or for a second person. They can play something else than the speakers, such as the next song |
| Pedals | 6.35 mm, stereo | In | One pedal, or two with a splitter |
| MIDI in, MIDI out | 3.5 mm, type A | Both | Play other synths, or be played by them, in time |
| USB | USB-C | Both | A keyboard, a DJ controller, a stick |
| Computer | USB-C | Both | Songs to and from a computer. Being its keyboard |
| Power | USB-C | In | Charging, also while playing |
| Module left, Module right | USB-C and two screws | Both | A theremin, a plate to strum, and [others](modules.md) |
| SD card | SD | Both | Songs and samples |

## Not there, and why

| Port | What it does | Why not |
|---|---|---|
| XLR through | Sends the same sound on to the next speaker | Speakers for a stage have it themselves |
| MIDI through | Sends on what comes in | MIDI out can do that in the program. Not written yet |
| MIDI with the large round plug | The same as MIDI with the small plug | A short adapter does it |
| RCA | DJ mixers and hi-fi | A cable from 6.35 mm does it |
| Clock or sync, 3.5 mm | Keeps small synths in time | MIDI carries it. For synths that only have sync, a module |
| Digital sound (S/PDIF, ADAT) | Sound to a studio without loss | Rare on instruments of this kind |
| Network, HDMI | | No use for it yet |

## What others have
Read on the makers' pages on 2026-12-26. "?" is not stated there.

| Instrument | Sound in | Sound out | Headphones | MIDI | Through | Battery |
|---|---|---|---|---|---|---|
| [Roland SP-404MKII](https://www.roland.com/global/products/sp-404mk2/specifications/) | 6.35 mm: stereo line, and a microphone or guitar | 2 x 6.35 mm, balanced | 6.35 and 3.5 mm | 3.5 mm | No | 6 AA |
| [Elektron Digitakt II](https://www.elektron.se/explore/digitakt-ii) | 2 x 6.35 mm, balanced | 2 x 6.35 mm, balanced | 6.35 mm | In, out | Yes | No |
| [OP-XY](https://teenage.engineering/products/op-xy) | 3.5 mm stereo, microphone inside | 3.5 mm stereo | The same | 3.5 mm | No | 16 hours |
| [EP-133](https://teenage.engineering/products/ep-133) | Stereo | Stereo | The same | 3.5 mm, type A | No | 4 AAA |
| [Circuit Tracks](https://novationmusic.com/products/circuit-tracks) | 2 x 6.35 mm | 2 x 6.35 mm | 3.5 mm | Large round plug | Yes | 4 hours |
| [Tracker Mini](https://polyend.com/tracker-mini/) | Stereo line | Stereo line | The same | 3.5 mm | No | 8 hours |
| [minilogue xd](https://www.korg.com/us/products/synthesizers/minilogue_xd/specifications.php) | None listed | 2 x 6.35 mm | Yes | In, out | No | No |
| [Zynthian V5.1](https://zynthian.org/technical-specifications) | 2 x 6.35 mm, balanced | 2 x 6.35 mm, balanced | 6.35 mm | Large round plug | Yes | No |

- None of these lists XLR. The large ones have 6.35 mm, balanced, and an XLR cable goes on with an adapter. Ours has XLR because
  it should go straight into a sound system
- Small ones have moved to 3.5 mm for MIDI. There are two ways to wire that plug, A and B. A is the standard now
- Most of them charge or run on USB-C
- Several send sound to a computer over the same USB cable, the Tracker Mini as 14 separate tracks. Ours only sends notes. That
  is worth adding, and needs no extra socket
