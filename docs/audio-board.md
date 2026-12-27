# Our own audio board

What it has to do, and how it could be made. Nothing is built, ordered or measured. "Estimate" is our own guess. Numbers
marked "calculated" come from `board/limits.ts`, and its tests fail when one of them no longer holds.

## In short
- 4 channels in, 6 channels out, one clock, one sound device in Linux
- **The ready driver for a Pi does not hold any more.** A Pi 4 sends two channels over its sound pins, not four or six.
  So the converters hang on a small USB sound chip, and Linux uses the driver that every USB sound card uses
- Four small boards instead of three: USB, converters, microphone, and headphones with speakers
- They need about four times the room that is in the case now

## What it must do

### Outputs
| Nr | Requirement | Why, and where it comes from | Test |
|---|---|---|---|
| 1 | Three separate pairs: **main** (XLR and speakers), **headphones**, **Amp** | Listening to the next song while the first one plays, and an amp with its own level. See [4 or 6](#4-or-6-channels-out) | A different tone on each of the 6. None is heard in another, 80 dB down or more |
| 2 | XLR left and right, balanced: +14 dBu (4 V) or more into 10 000 ohm, about 250 ohm in each contact | The input of a mixer. [PCM5242](https://www.ti.com/lit/ds/symlink/pcm5242.pdf): 2.1 V on each contact. Calculated: +14.3 dBu | Loudest tone into 10 000 ohm |
| 3 | An XLR to RCA cable, which joins contact 3 to ground, does no harm: **2 V (+8.4 dBu)**, half of the level of nr 2. No oscillation, distortion below 0.01 % | Many DJ systems have RCA. See [the grounded contact](#the-grounded-contact) | Contact 3 to ground, loudest tone, one hour, with 1 m and 10 m of cable. Look for oscillation up to 10 MHz. Then nr 2 again |
| 4 | 48 V coming back from a mixer does no harm, also when plugged in live, on or off | Some mixers send it on all inputs. See [48 V from outside](#48-v-from-outside) | 48 V through 2 x 6810 ohm, plugged in 20 times on and 20 times off. Then nr 2 and nr 20 again |
| 5 | **Amp**, one 6.35 mm stereo socket, is switched by the program: *mono*, left and right together and balanced, or *stereo*, left on the tip and right on the ring | An amp for instruments has one input. A cable from 6.35 mm to two RCA goes into a DJ system. See [Amp](#the-amp-socket) | Both settings with a stereo plug, a mono plug and an RCA cable |
| 6 | Amp starts silent, then *mono* at 10 dB below the loudest. It keeps no other setting after switching off | The setting nobody can be hurt by | Switch on 20 times with an amp connected |
| 7 | Both headphone sockets play the headphone pair, each with its own volume. The program sends the main mix there too, until somebody asks for another | Two people, or a lap and a table. Decided | Listen, then nr 1 |
| 8 | Headphones from 16 to 300 ohm, 100 mW or more into 32 ohm, starts quiet | [TPA6130A2](https://www.ti.com/lit/ds/symlink/tpa6130a2.pdf): 138 mW | 32 ohm on both, loudest, no clipping |
| 9 | Two speakers of 4 ohm, about 2.5 W each, off while headphones are in | [TPA2016D2](https://www.ti.com/lit/ds/symlink/tpa2016d2.pdf): 2.8 W | 4 ohm load. Noise of the microphone while they play |
| 10 | Nothing above 10 mV comes out while switching on or off, starting, or after a crash of the program | It would hurt ears and speakers | Oscilloscope on all outputs, 20 times each, also pulling the power |

### Inputs
| Nr | Requirement | Why, and where it comes from | Test |
|---|---|---|---|
| 11 | One combo socket: XLR for a microphone, 6.35 mm for an instrument. 48 V only ever reaches the XLR contacts | A guitar must never get 48 V | Meter on the tip and ring with 48 V on |
| 12 | Microphone: gain 0, and 9 to 60 dB in steps of 3 dB, by the program. About 2000 to 7000 ohm (estimate) | [PGA2505](https://www.ti.com/lit/ds/symlink/pga2505.pdf) | Each step within 0.5 dB |
| 13 | Microphone: noise at the input of -120 dBu or less at 30 dB of gain, 20 Hz to 20 kHz | The chip gives about -123 | 150 ohm instead of a microphone |
| 14 | Instrument: 1 million ohm, up to +10 dBu (2.4 V) | A pickup loses its high notes with less. The level is an estimate for loud active ones | 10 000 ohm in series loses less than 0.2 dB |
| 15 | **Line in: loudest +24 dBu (12.3 V)** in the setting *loud*, and +14 dBu (3.9 V) in *normal*. About 7500 ohm | The booth output of a DJ mixer, or RCA. Calculated: +24.5 and +14.7. See [Line in](#line-in) | +24 dBu without clipping, also while it is set to *normal* by mistake, then again nr 20 |
| 16 | A quiet source (-10 dBV, a phone or RCA) is 80 dB or more above the hiss | Calculated: 83 dB | Measure in *normal* |
| 17 | One built-in microphone, only used when chosen | Quick recordings | Record speech at 50 cm |
| 18 | At the same time: Line in (2 channels), the microphone, and *one* of instrument or built-in microphone | See [at the same time](#what-works-at-the-same-time) | Record 4 channels, a different tone in each |

### Sound and time
| Nr | Requirement | Why, and where it comes from | Test |
|---|---|---|---|
| 19 | 48 000 per second, 24 bit, one rate only | The instrument works at 48 000. One clock part instead of two | A tone of 1000 Hz against a known counter |
| 20 | From XLR out to Line in: noise 100 dB below the loudest, distortion below 0.01 %, level within 0.5 dB from 20 Hz to 20 kHz | A little below what the chips can do. The output gives 114 dB, the input 106 | A cable, and the free program REW |
| 21 | In and out again in 10 ms or less | More is felt while playing. Blocks of 64: 2.7 ms for two. Converters: about 1 ms. USB: 1 to 2 ms (estimate) | A click through the cable of nr 20 |
| 22 | All 10 channels on one clock, less than one sample between any two outputs, for an hour | With two clocks a click or a gap comes every few minutes | The same click on all 6, at the start and after an hour |

### 48 V for a microphone
| Nr | Requirement | Why, and where it comes from | Test |
|---|---|---|---|
| 23 | 44 to 52 V with 10 mA, through 6810 ohm in each contact, the two within 0.4 % | The standard for it (IEC 61938) | Meter, open and with a load of 10 mA |
| 24 | Off at start and after a crash. On only after somebody asks. The light for it shows the 48 V itself, not the setting | A ribbon microphone can break. A light that follows the setting can lie | Stop the program while it is on |
| 25 | Goes up over about 1.5 seconds. That input is silent for 3 seconds. Below 5 V within 5 seconds after switching off | No bang | Record while switching |
| 26 | Survives a short circuit of one or both contacts, 20 times | Plugging in with 48 V on. At most 14 mA in all, but the capacitors give amperes for a moment | Then nr 13 and nr 20 again |

### Everything else
| Nr | Requirement | Why, and where it comes from | Test |
|---|---|---|---|
| 27 | MIDI in and out, 3.5 mm type A. In is separated by light | The usual way for this plug. No hum from another instrument | Out to in, 10 000 messages, none lost |
| 28 | One stereo socket for two pedals, and four sliders: 10 bit or better, 100 times a second or more | Steps should not be heard | Move slowly, look for jumps |
| 29 | One sound device in Linux, with a driver that is in the Linux of the Pi. No kernel of our own | A driver of our own has to be repaired with every update | A new SD card, plug in, `aplay -l` |
| 30 | Sound to and from a computer over the `Computer` socket: 2 channels each way or more | Decided. Only software: the Pi acts as a sound card there. The audio board does nothing for it | Record on a computer for an hour |
| 31 | 5 V in, 4.75 to 5.25 V. At most 1.3 A, of which 0.7 A for the speakers on their own pair of wires | See [power](#power-and-heat) | Meter in series |
| 32 | Works in the closed case with the air around the boards at 60 °C. No part above 85 °C | The case is the heat sink | One hour at the loudest, with a thermometer on each chip |
| 33 | Boards touch the case at **one** point. Contact 1 of each XLR goes to the case at the socket, by the shortest way. All other sockets are insulated | More than one way for the current gives hum | Everything of nr 13 and nr 20 again in the closed case, also while charging |
| 34 | Every wire to a socket ends in a plug that fits one way only. Different numbers of contacts, so that two cannot be swapped | Wired by hand | Try to swap them |
| 35 | At most 17 mm high, with the plugs in | The place in the case | Calliper |
| 36 | 4 pins of the Pi and 2 contacts of the converters stay free, on test points | For what we forgot | Look at the drawing |
| 37 | Only our own 5 V comes in. No mains. A fuse or a current limit for each board, and 48 V is marked on the board | A short circuit must not reach the battery | Short each supply, on a bench supply with a limit |

## Why it is like this

### The driver
Read in the source of the Linux of the Pi, 6.12, on 2026-12-26:

- [The driver of the sound pins](https://github.com/raspberrypi/linux/blob/rpi-6.12.y/sound/soc/bcm/bcm2835-i2s.c) allows exactly
  2 channels each way. The Pi 4 has one line for sound in and one for sound out
- The plan was [this ready driver](https://github.com/raspberrypi/linux/blob/rpi-6.12.y/sound/soc/bcm/hifiberry_dacplusadcpro.c) for a
  PCM5242 and a PCM1863. It is one pair each way. **So it does not work for 4 channels out, nor for 6**

| Way out | Good | Bad |
|---|---|---|
| **A USB sound chip on our board, [XMOS XU316](https://www.xmos.com/xcore-ai) (recommended)** | The driver is in every Linux. One device, one clock, 6 out and 4 in. The [program for the chip](https://github.com/xmos/sw_usb_audio) is ready and free to use on their chips. Works on any computer, so it can be tested without a Pi | One more chip (about $10) and board. We set up its program with their tool, which may ask for an account. Takes one of the two free USB sockets |
| A Pi 5 | Has 4 lines each way. Drivers for 8 channels are there, only for the Pi 5 | More power and heat. The plan for the case and the battery starts again |
| A bought module, [miniDSP MCHStreamer](https://www.minidsp.com/products/usb-audio-interface/mchstreamer) | Does what the USB chip does, ready made. Good for the first test | About $105 to $180, and one more board |
| Extra chips that fool the Pi, as in the driver `audioinjector-octo` | Stays on the Pi 4 | A driver of our own. Channels can change places, and then the headphone sound goes to the speakers on stage |
| Two sound cards | Cheap | Two clocks. Does not meet nr 22 and nr 29 |

**So that nothing is lost if this choice changes**, the converter board only has converters and a plain plug for digital sound.
That plug fits a Pi 5, a bought module or our USB board. On a Pi 4 alone it plays the main pair with the ready driver.

The app has to learn it too: it opens one device with 2 channels now, and needs 6.

### 4 or 6 channels out
| | 4 | **6 (recommended)** |
|---|---|---|
| Amp plays | The same as XLR, at the same level | What we want: own level, own tone, own delay |
| Mono or stereo at Amp | A relay and two or more amplifiers | The program does it, no switch |
| Parts | Relay $1, amplifiers $2 to 3 | A third converter $3 to 7, half an amplifier chip, about $5 to 10 more |
| Room | About the same | About 3 cm² more |

An amp for instruments wants about 10 dB less than a mixer. With 4 channels, turning it down also turns down the XLR. The
USB chip can do either. The three converters are the same chip with another address (0x4d, 0x4c, 0x4e).

### The Amp socket
Tip and ring each have their own channel and their own 250 ohm. So no setting and no plug can do harm.

| Set to | Plug | What comes out |
|---|---|---|
| Mono | Stereo plug into a balanced input | Everything, +14 dBu at most |
| Mono | Mono plug (a guitar cable). It joins the ring to ground | Everything, half the level. The ring gives 12 mA into the ground, which it can |
| Mono | Cable to two RCA | Both sides play, but one is upside down. Added together they cancel. Harmless, sounds wrong |
| Stereo | Cable to two RCA | Left and right, 2 V |
| Stereo | Mono plug | Only left |
| Stereo | Stereo plug into a balanced input | Only what differs between left and right. The voice in the middle is gone. Harmless, sounds wrong |

### The grounded contact
The amplifier of contact 3 then works into 250 ohm, and has to take 11.9 mA. The [OPA1679](https://www.ti.com/lit/ds/symlink/opa1679.pdf)
does 24 mA at 85 °C (figure 6-23), and 0.38 V are left before it clips (calculated). TI asks for about 50 ohm in series against
oscillation with long cables (section 8.1.1), and there is 250. **Not certain:** that figure is for a supply of 18 V and ours has
4.5 V, and the data sheet gives no distortion for this case. So nr 3 has to be measured on the first board.

### 48 V from outside
- A relay for each output joins the socket to ground while it is off. That is also the mute at switch-on
- 200 ohm sit between socket and electronics, then two diodes to the supplies (BAT54S), then 50 ohm
- Plugged in live: 0.24 A for a moment, and the diodes take 0.6 A. After that 6.8 mA for as long as it lasts, which the
  amplifier can take while it plays on (calculated)
- The supplies need a part that eats what the diodes send there (SMAJ5.0A on each)

### Line in
One stereo socket has two signals and a ground, so it is not balanced. A balanced output plugs in with a cable that uses contact 2 and
ground of each side. Transformers in the cable help if it hums.

Each side goes to two inputs of the converter: one directly through 10 000 ohm, one with a divider. The program picks. The one
not in use then gets at most 1.8 mA, below the 5 mA that the chip survives (calculated).

A booth output of +24 dBu is the most a mixer usually has. **There is no XLR through on the deck**: speakers for a stage have it.

### What works at the same time
The [PCM1865](https://www.ti.com/lit/ds/symlink/pcm1865.pdf) has 4 channels and is as large as the PCM1863, which has 2.
It costs about $3.50 more, and a second line to the USB chip.

| Channel | Gets |
|---|---|
| 1, 2 | Line in left and right |
| 3 | Microphone |
| 4 | Instrument or built-in microphone |

With the smaller chip it would be Line in *or* a microphone. Singing over a song from a phone would not work.

### Silence at switch-on and off
1. Power comes. Relays are at rest, so all sockets are joined to ground. Converters are muted by their own contact
2. The USB chip starts the clock and sets up the converters
3. The program opens the device, sends silence, and only then switches the relays

Off goes the other way round. When 5 V drops, the relays fall by themselves.

### Power and heat
Estimates, in watts:

| Part | While playing | At most |
|---|---|---|
| USB chip | 0.4 | 0.5 |
| Converters and clock | 0.5 | 0.6 |
| Amplifiers of the outputs | 0.3 | 0.3 |
| Three relays | 0.3 | 0.3 |
| Microphone and 48 V | 0.6 | 1.3 |
| Headphones | 0.2 | 0.4 |
| Speakers | 0.5 | 3 |
| **All** | **2.8** | **6.4** |

[hardware.md](hardware.md) has 1.3 and 5 for these. With the pad lights limited, everything at its most then comes to about 29.9 W, and the charging board gives 30 W.
Too close: a second supply or a limit on the speakers is needed.

| Supply | Made from 5 V by | For |
|---|---|---|
| +4.5 V and -4.5 V | [LM27762](https://www.ti.com/lit/ds/symlink/lm27762.pdf) | Outputs |
| 3.3 V, two or three of them | [TPS7A2033](https://www.ti.com/lit/ds/symlink/tps7a20.pdf) | Converters, clock |
| +5 V and -5 V, clean | On the microphone board | The PGA2505 does not work with 4.5 V |
| 48 V, 20 mA | On the microphone board. TI has [a tested circuit](https://ti.com/document-viewer/lit/html/tidt235) | Microphone |

## How it hangs together
```
Pi 4 --USB--> D: USB chip --digital sound--> A: converters --> relays --> XLR left, XLR right
  |                                          |    |     \---> relay ---> Amp
  |                                          |    +--headphone pair---> C: headphones 1 and 2
  |                                          |    +--main pair--------> C: speakers
  |                                          +<-- Line in
  |                                          +<-- B: microphone, instrument
  |                                          +<-- C: built-in microphone
  +--SPI, two wires-----> B: gain, 48 V on
  +--I2C, serial--------> C: volumes, sliders, pedals, MIDI
  +--Computer socket----> sound to and from a computer (software)
```

| Board | What is on it | Size (estimate), mm |
|---|---|---|
| A, converters | 3 x PCM5242, PCM1865, clock, output amplifiers, relays, ±4.5 V, 3.3 V | 100 x 56.5 |
| B, microphone | One preamp, instrument input, 48 V, ±5 V | 65 x 45 |
| C, headphones and the rest | 2 headphone amps, speaker amp, MIDI, pedals, sliders, built-in microphone | 65 x 56.5 |
| D, USB | XU316, its memory, its supplies | 40 x 35 |

| Cable | What goes over it |
|---|---|
| D to A, 16 wires | Three clocks, 3 lines out, 2 lines in, control (I2C), mute, 5 of ground. The clock is on A. As short as possible |
| A to B, 8 wires | Microphone (2), instrument, ground between them. 5 V has its own pair |
| A to C, 8 wires | Headphone pair, main pair, built-in microphone, ground between them |
| Pi to B, Pi to C | Control, 3.3 V, ground |
| To the sockets | 3 wires for each XLR and for Amp, Line in and combo. Shielded for everything that comes in |

- The plugs are JST PH, upright, about 6 mm high. The wire to a socket is soldered there
- **Room in the case:** all four are about 13 700 mm². The place now is 65 x 56.5 mm, a quarter of that. Add about 15 mm on one side of
  each for plugs. A slightly thicker case is probably the cheapest way. Not calculated
- B stays as far from the charging board and the speakers as the case allows. D sits next to the Pi

## What others do: pedal-codec
[pedal-codec](https://github.com/pedal-science/pedal-codec) is an audio board for a Pi in a guitar pedal, with one chip for in and out (TAC5212).
Read on 2026-12-26. There are two versions. The one with combo inputs, 48 V and XLR outputs has a checked schematic and no
layout. The smaller one that came after it is laid out, but has no 48 V and no XLR outputs. We found no sign that either was made, so all their numbers
are simulated.

| | They | We |
|---|---|---|
| 48 V made by | One converter to 27 V, a doubler, a filter with a transistor | A chip from TI and a clean regulator |
| 48 V switched by | A real switch on the panel. The program can only see it | The program, off at start |
| Protection of the microphone input | 23.5 µF, 10 ohm, diodes to the supply (SS14), 22 ohm | Not designed yet |
| 48 V coming back into the XLR outputs | Blocked by capacitors (2 x 47 µF, 63 V in each contact), then diodes. 4.25 A for a moment when a contact is shorted, 13.4 mA at most in the amplifier | No capacitors: relay, 200 ohm and diodes. 0.24 A for a moment |
| Loudest at XLR | +8.1 dBu, from 5 V only | +14.3 dBu, from ±4.5 V |
| Driver | None in Linux yet. TI's was sent in, and changes were asked for. They set up the chip from a program | In Linux already |
| Channels | 2 in, 2 out | 4 in, 6 out |

What we take from it as ideas:

- The light is lit by the 48 V itself (nr 24)
- 48 V rises over 1.5 seconds with the input silent for 3 (nr 25). In their simulation 0.3 seconds gave a loud thump
- A shorted contact puts 0.34 W into its 6810 ohm. One small resistor is too weak, they use two in series
- Their capacitors differ by up to 20 %, which lets some hum through. A reason to stay without them at our outputs
- Quieter for the microphone input of a stage box: they have a switch of -20 dB. We can turn down the main pair in the program
- A real switch for 48 V is safer than a program. Worth thinking about, there is little room for it on the back

Their chip has no driver in Linux and only one pair out, so it does not change our choice. An XLR cable with a grounded contact is not in what we read.

**May we use parts of it?** Yes. The hardware and its documents are under
[CERN-OHL-P 2.0](https://github.com/pedal-science/pedal-codec/blob/main/LICENSE-CERN-OHL-P), the free kind: our board does not have to
get the same licence. The scripts are MIT. If we copy a part of the design, we have to:

1. Keep their notices: copyright 2026 Rik Hemsley, the link to the source, and the licence with its "no warranty"
2. Say that we changed it, with the date and what
3. Put a copy of the licence next to our files
4. Let everyone who gets a deck see those notices, for example under "Licences" in the app

Nothing of it is in our board. Whether to use any is not decided.

## To decide
| Question | Our advice |
|---|---|
| 4 or 6 channels out | 6. About $5 to 10 more, and Amp gets its own level |
| How Linux gets the sound | The USB chip. First try the converter board with a bought module or a Pi 5, before our USB board is made |
| Is the extra money all right | About $25 more in parts for each deck. For the design about $650 to $950 more (one more board made twice, a kit to try, more review). Estimates |
| Only 48 000 per second | Yes. One clock |
| Line in and microphone together | Yes, the PCM1865 |
| USB chip on its own board | Yes, until it works. Later it can move onto A |
| 48 V: by the program or a real switch | By the program, with the light on the 48 V itself. Ask the reviewer |
| Is 48 V needed at all | Keep it, on its own board. Everything else works without that board |
| Room in the case | Make the place for four boards before their outlines are fixed |
| Parts from pedal-codec | Not now. Look again at its microphone protection when board B starts |
| Who reviews it | Somebody with experience, before anything is ordered. The 48 V first |

## Not checked
- Everything that needs a real board: hum, noise, heat, distortion with a grounded contact
- The conditions for downloading the tool of XMOS. The page did not open
- How the USB chip's program is set to 6 out and 4 in with these converters. It is described as possible, not tried
- Whether the LM27762 can be had where the boards are made. It was not in the list of that shop
- The drawing of the JST plugs
- What Linux does with sound out of `Computer` and the USB chip at the same time. Those have two clocks, so the program has to even them out
