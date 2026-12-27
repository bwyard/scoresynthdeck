# Ports

What goes in and out of the deck, what each port is for, and what other instruments have. This is the design `modules` in
`ui/src/device/designs.ts`. Nothing of it is built.

## Ours

| Port | Plug | In or out | Use |
|---|---|---|---|
| In | Combo: XLR or 6.35 mm | In | A microphone, or a guitar or other instrument |
| Line in | 6.35 mm, stereo | In | A synth, a phone, a DJ mixer |
| XLR left, XLR right | XLR, balanced | Out | A sound system, a mixer, studio speakers |
| Amp | 6.35 mm, balanced | Out | An amp for instruments. Left and right together |
| Headphones 1 and 2 | 3.5 mm, stereo | Out | On a table, and on a lap or for a second person |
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
| XLR through | Sends the sound of a microphone or a speaker cable on, unchanged | See [XLR through](#xlr-through) |
| MIDI through | Sends on what comes in | MIDI out can do that in the program. Not written yet |
| MIDI with the large round plug | The same as MIDI with the small plug | A short adapter does it |
| RCA | DJ mixers and hi-fi | Two cables from XLR to RCA do it. Not from Amp: that has left and right together |
| Clock or sync, 3.5 mm | Keeps small synths in time | MIDI carries it. For synths that only have sync, a module |
| Digital sound (S/PDIF, ADAT) | Sound to a studio without loss | Rare on instruments of this kind |
| Network, HDMI | | No use for it yet |

## XLR through
It has two uses, and neither needs a socket on the deck:

- **To the next speaker.** Speakers for a stage can have it themselves: the [QSC K.2](https://manualmachine.com/qsc/k82/7198695-user-manual)
  has two XLR outputs for this
- **A singer's microphone to the deck and to the mixer at once.** A small
  [splitter box](https://www.soundonsound.com/sound-advice/q-should-use-active-or-passive-mic-splitter) does it for any
  microphone. In the deck it would be a third XLR socket, and 48 V could reach it from two sides

The Zynthian has "through" for MIDI, not for XLR. Its sound sockets are 6.35 mm.

## Is XLR old?
Old, and still what stages use. Large shows send many channels over a network cable (Dante, AES67), but microphones and
small systems stay on XLR. A network socket would not fit most speakers or DJ gear, so XLR is the one to have.

| To | Cable |
|---|---|
| Stage speakers, a mixer | XLR to XLR |
| Studio speakers with 6.35 mm | XLR to 6.35 mm, balanced |
| A DJ system such as the [XDJ-RX3](https://www.pioneerdj.com/en/product/all-in-one-system/xdj-rx3/black/specs/) | XLR to RCA, two of them, into LINE or AUX. Its XLR inputs are for microphones: too sensitive for the deck |
| From that DJ system into the deck | Its BOOTH output (6.35 mm), or RCA, into Line in with a cable that joins left and right in one plug |

The XLR outputs have to keep working when an RCA cable connects one of their two signal wires to ground. That is a demand
on the audio board.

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
