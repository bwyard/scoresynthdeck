# Our own audio board

What it has to do, and how it could be made. Nothing is built, ordered or measured. "Estimate" is our own guess. Numbers
marked "calculated" come from `board/limits.ts`, and its tests fail when one of them no longer holds.

## In short
- 4 channels in, 6 channels out, one clock, one sound device in Linux
- **The deck gets a Raspberry Pi 5.** It sends and receives up to 8 channels over its own sound pins, with a driver that is
  already in its Linux. So there is no USB sound chip
- Three small boards: converters, microphone, and headphones with speakers. The first one is useful alone, and the microphone
  board can come later
- They need about three times the room that is in the case now

**Where it stands:** the converter board has a complete schematic and every part has its place, both as code in [`board`](../board/README.md).
KiCad finds no errors in the schematic. The wires between the parts are not drawn yet, and nobody else has looked at it.
Nothing is bought for now. [The next step](#the-next-step) is below.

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
| 19 | 48 000 per second, 24 bit, one rate only | The instrument works at 48 000. One clock | A tone of 1000 Hz against a known counter |
| 20 | From XLR out to Line in: noise 100 dB below the loudest, distortion below 0.01 %, level within 0.5 dB from 20 Hz to 20 kHz | A little below what the chips can do. The output gives 114 dB, the input 106 | A cable, and the free program REW |
| 21 | In and out again in 10 ms or less | More is felt while playing. Blocks of 64: 2.7 ms for two. Converters: about 1 ms | A click through the cable of nr 20 |
| 22 | All channels on one clock, less than one sample between any two outputs, for an hour | With two clocks a click or a gap comes every few minutes | The same click on all 6, at the start and after an hour |

### 48 V for a microphone
| Nr | Requirement | Why, and where it comes from | Test |
|---|---|---|---|
| 23 | 44 to 52 V with 10 mA, through 6810 ohm in each contact, the two within 0.4 % | The standard for it (IEC 61938) | Meter, open and with a load of 10 mA |
| 24 | Switched by the program. Off at start and after a crash. On only after somebody asks. The light for it shows the 48 V itself, not the setting | A ribbon microphone can break. A light that follows the setting can lie | Stop the program while it is on |
| 25 | Goes up over about 1.5 seconds. That input is silent for 3 seconds. Below 5 V within 5 seconds after switching off | No bang | Record while switching |
| 26 | Survives a short circuit of one or both contacts, 20 times | Plugging in with 48 V on. At most 14 mA in all, but the capacitors give amperes for a moment | Then nr 13 and nr 20 again |

### Everything else
| Nr | Requirement | Why, and where it comes from | Test |
|---|---|---|---|
| 27 | MIDI in and out, 3.5 mm type A. In is separated by light | The usual way for this plug. No hum from another instrument | Out to in, 10 000 messages, none lost |
| 28 | One stereo socket for two pedals, and four sliders: 10 bit or better, 100 times a second or more | Steps should not be heard | Move slowly, look for jumps |
| 29 | One sound device in Linux, with a driver that is in the Linux of the Pi. No kernel and no driver of our own | A driver of our own has to be repaired with every update | A new SD card, plug in, `aplay -l` |
| 30 | Sound to and from a computer over the `Computer` socket: 2 channels each way or more | Decided. Only software: the Pi acts as a sound card there. The audio board does nothing for it | Record on a computer for an hour |
| 31 | 5 V in, 4.75 to 5.25 V. At most 1.2 A, of which 0.6 A for the speakers on their own pair of wires | See [power](#power-and-heat) | Meter in series |
| 32 | Works in the closed case with the air around the boards at 60 °C. No part above 85 °C | The case is the heat sink | One hour at the loudest, with a thermometer on each chip |
| 33 | Boards touch the case at **one** point. Contact 1 of each XLR goes to the case at the socket, by the shortest way. All other sockets are insulated | More than one way for the current gives hum | Everything of nr 13 and nr 20 again in the closed case, also while charging |
| 34 | Every wire to a socket ends in a plug that fits one way only. Different numbers of contacts, so that two cannot be swapped | Wired by hand | Try to swap them |
| 35 | At most 17 mm high, with the plugs in | The place in the case | Calliper |
| 36 | 3 pins of the Pi and 2 contacts of the converters stay free, on test points | For what we forgot | Look at the drawing |
| 37 | Only our own 5 V comes in. No mains. A fuse or a current limit for each board, and 48 V is marked on the board | A short circuit must not reach the battery | Short each supply, on a bench supply with a limit |

## Why it is like this

### The driver
Read on 2026-12-26. Nothing of it is tried on a real Pi 5.

| Question | Answer | Where it says so |
|---|---|---|
| How many lines for sound reach the pins? | **Four in and four out**, each with 2 channels | [Raspberry Pi's paper on I2S](https://pip-assets.raspberrypi.com/categories/1259-audio-camera-and-display/documents/RP-009699-WP-1-Using%20the%20I2S%20peripherals%20on%20Raspberry%20Pi%20SBCs.pdf), tables 3 and 4. The same in [the document of the chip](https://datasheets.raspberrypi.com/rp1/rp1-peripherals.pdf), 3.7.1, and in [its driver for the pins](https://github.com/raspberrypi/linux/blob/rpi-6.12.y/drivers/pinctrl/pinctrl-rp1.c) |
| "Only two are connected to usable pins"? | That is about the three sound *units* in the chip, not about lines. The two are the same pins twice: one unit makes the clock, the other follows one | The same paper, "Raspberry Pi 5" |
| 6 out and 4 in at once? | Yes, on one clock, when the program opens **6 in and 6 out**. Two of the inputs stay silent | [The ready driver](https://github.com/raspberrypi/linux/blob/rpi-6.12.y/sound/soc/bcm/rpi-simple-soundcard.c), `hifiberry-dac8x`: up to 8 each way, and as many in as out. [The driver below it](https://github.com/raspberrypi/linux/blob/rpi-6.12.y/sound/soc/dwc/dwc-i2s.c) takes 2, 4, 6 or 8 |
| Has anybody done it? | HiFiBerry sells 8 out with 8 in for the Pi 5, and [shows it recording 8 channels](https://www.hifiberry.com/docs/projects/build-a-multi-channel-digital-audio-workstation-daw/) | We found no measurement with all in and out at the same time |
| Who makes the clock? | The Pi. 3.072 MHz, which is exactly one twentieth of its sound clock of 61.44 MHz | [The list of its clocks](https://github.com/raspberrypi/linux/blob/rpi-6.12.y/arch/arm64/boot/dts/broadcom/rp1.dtsi) |

What follows from it:

- **No driver of our own.** `dtoverlay=hifiberry-dac8x` is enough for the first test. It looks at GPIO5: joined to ground means that there are
  inputs. So the board joins it to ground through 1000 ohm
- That setting also takes GPIO24, 26 and 27, which we do not need. A file of our own of about 40 lines gives those back. It is a
  setting, not a driver
- The program has to open it with **32 bits**. The ready driver does not fix the speed of the clock, and with 24 bits it becomes 48 instead of 64
  steps for each sample
- Linux does not know which converters are there. So **our program sets them up** over I2C at every start: volume, which input,
  and that they take their clock from the Pi. The converters stay silent until that is done
- A Pi gives no fast clock (MCLK). The PCM5242 and the PCM1865 make it themselves from the slow one, both data sheets describe that. The
  first chip needs a setting for it, the second does it by itself
- If the clock of the Pi turns out to be too restless, the board makes it: there is a place for an oscillator of 24.576 MHz, left empty at first. The
  PCM1865 then leads and the Pi follows, on the same pins. That needs only another setting file, not another board

A Pi 4 has one line each way, so it can only play the main pair. Before this choice the plan was a USB sound chip on a fourth board. That
is still the way out if the Pi 5 disappoints: the converter board would stay the same.

The app has to learn it too: it opens one device with 2 channels now, and needs 6.

### The pins of the Pi
| Pins | For |
|---|---|
| GPIO18, 19 | Clock for each bit, and for left and right |
| GPIO21, 23, 25 | Out: main, headphones, Amp |
| GPIO20, 22 | In: Line in, then microphone with instrument |
| GPIO2, 3 | I2C: the four converters, the first headphone amp, speakers, sliders and pedals |
| GPIO12, 13 | A second I2C, for the second headphone amp. Both have the same address, which cannot be changed |
| GPIO6 | Silences the converters. Silent until the program says otherwise |
| GPIO16, 17 | Relays of the XLR sockets, and of Amp |
| GPIO8, 9, 10, 11 | SPI: gain of the microphone |
| GPIO7 | 48 V on. Off until the program says otherwise |
| GPIO14, 15 | MIDI in and out (`midi-uart0-pi5`) |
| GPIO5 | Joined to ground on the converter board, see above |
| **Free** | GPIO0, 1 and 4. With our own setting file also 24, 26 and 27 |

The Pico with the keys and pads, the card reader, `USB` and the modules use no pins, they are on USB. A fan has its own plug on a Pi 5.

### 4 or 6 channels out
| | 4 | **6 (recommended)** |
|---|---|---|
| Amp plays | The same as XLR, at the same level | What we want: own level, own tone, own delay |
| Mono or stereo at Amp | A relay and two or more amplifiers | The program does it, no switch |
| Parts | Relay $1, amplifiers $2 to 3 | A third converter $3 to 7, half an amplifier chip, about $5 to 10 more |
| Room | About the same | About 3 cm² more |

An amp for instruments wants about 10 dB less than a mixer. With 4 channels, turning it down also turns down the XLR. The
Pi 5 can do either. The three converters are the same chip with another address (0x4d, 0x4c, 0x4e).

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
It costs about $3.50 more, and a second line to the Pi.

| Channel | Gets |
|---|---|
| 1, 2 | Line in left and right |
| 3 | Microphone |
| 4 | Instrument or built-in microphone |

With the smaller chip it would be Line in *or* a microphone. Singing over a song from a phone would not work.

### Silence at switch-on and off
1. Power comes. Relays are at rest, so all sockets are joined to ground. Converters are muted by their own contact
2. The program opens the sound device and sends silence, so the clock runs
3. It sets up the converters, takes away their mute, and only then switches the relays

Off goes the other way round. When 5 V drops, the relays fall by themselves.

### Power and heat
In watts. The Pi is from its maker, the rest are estimates:

| Part | While playing | At most |
|---|---|---|
| Converters | 0.5 | 0.6 |
| Amplifiers of the outputs | 0.3 | 0.3 |
| Three relays | 0.3 | 0.3 |
| Microphone and 48 V | 0.6 | 1.3 |
| Headphones | 0.2 | 0.4 |
| Speakers | 0.5 | 3 |
| **The three boards** | **2.4** | **5.9** |
| Pi 5 | 5 (estimate) | [10.1](https://www.raspberrypi.com/news/reducing-raspberry-pis-carbon-footprint-with-the-right-low-power-modes/) |

- The same page gives 3.0 W for a Pi 5 that does nothing, and 6.8 W at full work without cooling, because it slows down at 80 °C. A Pi 4: 2.6 and 6.2 W
- The deck with everything at its most, and the pad lights limited, comes to about **33 W. The charging board is good for 30.** So a second supply
  for lights and speakers is needed, or a limit on both. The numbers are in [hardware.md](hardware.md#power)
- Playing makes about 2 W more heat than planned for the Pi 4, and at full work about 4 W more in one spot. The block of metal
  from the chip to the case matters more now. Test it before the case is made

| Supply | Made from 5 V by | For |
|---|---|---|
| +4.5 V and -4.5 V | [LM27762](https://www.ti.com/lit/ds/symlink/lm27762.pdf) | Outputs |
| 3.3 V, two or three of them | [TPS7A2033](https://www.ti.com/lit/ds/symlink/tps7a20.pdf) | Converters, clock |
| +5 V and -5 V, clean | On the microphone board | The PGA2505 does not work with 4.5 V |
| 48 V, 20 mA | On the microphone board. TI has [a tested circuit](https://ti.com/document-viewer/lit/html/tidt235) | Microphone |

### The converter board in numbers
All calculated, or read in data sheets:

- 190 parts on one side of 100 x 56.5 mm, 4 layers. Four screws of M2.5, without metal around them
- The filter behind the converters takes 0.3 dB off at 20 000 Hz. That is part of the 0.5 dB of nr 20
- **5 V has to be 4.81 V or more at the plug for a steady -4.5 V.** Between 4.75 and 4.81 V that supply sinks a little, and 0.3 V are still
  left before a grounded contact clips. More noise may come through then, so a short, thick wire for 5 V is worth it
- The fuse (0.52 A in a warm case) comes back by itself after a short circuit. The board takes about 0.33 A (estimate)
- Nine test points: all six supplies, ground, and two spare contacts of the converter for the inputs

## How it hangs together
```
Pi 5 --sound pins------> A: converters --> relays --> XLR left, XLR right
  |                      |    |     \---> relay ---> Amp
  |                      |    +--headphone pair---> C: headphones 1 and 2
  |                      |    +--main pair--------> C: speakers
  |                      +<-- Line in
  |                      +<-- B: microphone, instrument
  |                      +<-- C: built-in microphone
  +--SPI, one wire-----> B: gain, 48 V on
  +--I2C, serial-------> C: volumes, sliders, pedals, MIDI
  +--its USB-C socket--> Computer: sound and notes to and from a computer (software)
```

| Board | What is on it | Size (estimate), mm | When |
|---|---|---|---|
| A, converters | 3 x PCM5242, PCM1865, output amplifiers, relays, ±4.5 V, 3.3 V | 100 x 56.5 | First |
| C, headphones and the rest | 2 headphone amps, speaker amp, MIDI, pedals, sliders, built-in microphone | 65 x 56.5 | Second |
| B, microphone | One preamp, instrument input, 48 V, ±5 V | 65 x 45 | Last. Nothing else waits for it |

**Board A alone, with a Pi 5, already plays to XLR and Amp and records from Line in.** The inputs for B and C are quiet while nothing is
plugged in there.

| Cable | What goes over it | Contacts |
|---|---|---|
| Pi to A, sound | 2 clocks, 3 lines out, 2 lines in, ground between them. 15 cm at most | 12 |
| Pi to A, control | I2C (2), mute, 2 relays, GPIO5, ground | 7 |
| Charging board to A | 5 V, ground | 2 |
| B to A | Microphone (2), instrument, ground between them | 6 |
| A to C | Headphone pair, balanced (4), main pair (2), built-in microphone, ground between them | 10 |
| Pi to B, Pi to C | Control, 3.3 V, ground | Not counted yet |
| A to each XLR | Contacts 2 and 3, and the screen of the wire. Contact 1 goes to the case at the socket | 3 |
| A to Amp | Tip, ring, 2 of ground | 4 |
| A to Line in | Left, right, 3 of ground | 5 |

- The plugs are JST PH, upright, about 6 mm high. The wire to a socket is soldered there
- **Room in the case:** all three are about 12 200 mm². The place now is 65 x 56.5 mm, a third of that. Add about 15 mm on one side of
  each for plugs. A slightly thicker case is probably the cheapest way. Not calculated
- A Pi 5 is as large as a Pi 4, but its network socket is on the other side of the USB sockets, and its USB-C and screen plugs
  moved. The drawings still show a Pi 4
- B stays as far from the charging board and the speakers as the case allows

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
| Driver | None in Linux yet for the chip. TI's was sent in, and changes were asked for. They set up the chip from a program | A ready one for the Pi 5. The chips are set up from our program, as they do |
| Channels | 2 in, 2 out | 4 in, 6 out |

What we take from it as ideas:

- The light is lit by the 48 V itself (nr 24)
- 48 V rises over 1.5 seconds with the input silent for 3 (nr 25). In their simulation 0.3 seconds gave a loud thump
- A shorted contact puts 0.34 W into its 6810 ohm. One small resistor is too weak, they use two in series
- Their capacitors differ by up to 20 %, which lets some hum through. A reason to stay without them at our outputs
- Quieter for the microphone input of a stage box: they have a switch of -20 dB. We can turn down the main pair in the program
- A real switch for 48 V is safer than a program. Decided: the program, with nr 24 as the answer to that

Their chip has only one pair out, so it does not change our choice. An XLR cable with a grounded contact is not in what we read.

**May we use parts of it?** Yes. The hardware and its documents are under
[CERN-OHL-P 2.0](https://github.com/pedal-science/pedal-codec/blob/main/LICENSE-CERN-OHL-P), the free kind: our board does not have to
get the same licence. The scripts are MIT. If we copy a part of the design, we have to:

1. Keep their notices: copyright 2026 Rik Hemsley, the link to the source, and the licence with its "no warranty"
2. Say that we changed it, with the date and what
3. Put a copy of the licence next to our files
4. Let everyone who gets a deck see those notices, for example under "Licences" in the app

Nothing of it is in our board. Whether to use any is not decided.

## Decided
| What | Since |
|---|---|
| Raspberry Pi 5, its own sound pins, no USB sound chip | 2026-12-26 |
| Two pairs or more: main, and headphones with their own sound | 2026-12-26 |
| 48 V stays, switched by the program, on the microphone board. That board may come last | 2026-12-26 |
| No XLR through | 2026-12-26 |

## To decide
| Question | Our advice |
|---|---|
| 4 or 6 channels out | 6. About $5 to 10 more, and Amp gets its own level. The Pi 5 has room for it, and it costs no other driver |
| Only 48 000 per second | Yes. One clock |
| Line in and microphone together | Yes, the PCM1865 |
| Power | A second supply for the pad lights and the speakers. The charging board alone is 3 W short |
| Room in the case | Make the place for three boards before their outlines are fixed |
| Parts from pedal-codec | Not now. Look again at its microphone protection when board B starts |
| Who reviews it | Somebody with experience, before anything is ordered |

**Money (estimates).** Without the USB chip: about $13 less in parts for each deck, and one board less to design, about $500 with both tries.
A Pi 5 costs more than a Pi 4, look up today's price before buying. The first board, two tries with a review of it: about $700.

## The next step
Nothing has to be bought for the first two:

1. The app opens 6 channels, on any sound card that has them
2. Somebody with experience looks at the schematic of board A and the places of its parts (done, see [`board`](../board/README.md)). Then the wires
3. A Pi 5 alone, still without a board: load the setting, open 6 in and 6 out, join GPIO21 to 20 and GPIO23 to 22 with a wire, and see
   whether what goes out comes back. That proves the driver for the price of a Pi
4. Only then order board A

## Not checked
- The driver on a real Pi 5, with 6 in and 6 out at once. It is only read in the source
- How restless the clock of the Pi 5 is, and what that does to nr 20
- Everything that needs a real board: hum, noise, heat, distortion with a grounded contact
- Whether the LM27762 can be had where the boards are made. It was not in the list of that shop
- The drawing of the JST plugs. Their pads are those of KiCad's library. The same for the PCM1865 and the large protection diodes
- Which contact is nr 1 on the two small parts with three legs (BAT54S, MMBT3904): their data sheets draw them without numbers
- The number of the spare oscillator. It is put together from a table
- Whether all parts of board A can be had, and what they cost together
- The height of board A with the plugs in (nr 35)
- What Linux does with sound out of `Computer` and the converters at the same time. Those have two clocks, so the program has to even them out
