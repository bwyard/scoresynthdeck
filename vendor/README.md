# Code of others, changed by us

## mi-plaits-dsp
A Rust version of the sounds of Plaits by Mutable Instruments, by Oliver Rockstedt.

- **From:** [sourcebox/mi-plaits-dsp-rs](https://github.com/sourcebox/mi-plaits-dsp-rs), commit
  `d615458aab7239eee544811de8d76ae7ac6b07db` of 19 November 2026. Its version number is 0.1.0
- **Left out:** the tests, the examples and the files for GitHub. Everything in `src` is there
- **Changed:** `src/utils/random.rs`, `init` in `src/voice.rs`, in every engine and in
  `src/speech/lpc_speech_synth_controller.rs`

**What we changed, and why:**

**The random numbers.** Those for wind, rain and other noise came from one place for the whole
program. When two threads made sound at the same moment, each changed the noise of the other. Now every thread has its
own place. Synth Deck puts the numbers of a voice there before it plays a piece, and takes them back after it, so
nothing else can touch them. The numbers themselves are worked out as before.

**`init`.** It left a little of the last note in some engines, so a voice that was used before did not start exactly as
a new one. Now it puts everything back. It takes no memory, so the sound thread can call it. A voice that is new sounds
as before.

**To compare it with the original:**
```
git clone https://github.com/sourcebox/mi-plaits-dsp-rs original
git -C original checkout d615458aab7239eee544811de8d76ae7ac6b07db
diff -r original/src vendor/mi-plaits-dsp/src
```

### Licences
The Rust version has the MIT License, copyright (c) 2022 Oliver Rockstedt: [LICENSE.txt](mi-plaits-dsp/LICENSE.txt).

It was made from [the code of Plaits](https://github.com/pichenettes/eurorack), which has the MIT License too:

> Copyright 2012, 2014, 2015, 2016, 2017, 2021 Emilie Gillet.
>
> Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
> documentation files (the "Software"), to deal in the Software without restriction, including without limitation the
> rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to
> permit persons to whom the Software is furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all copies or substantial portions of the
> Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
> WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
> COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
> OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
