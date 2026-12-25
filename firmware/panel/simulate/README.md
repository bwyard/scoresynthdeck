# Try the firmware without a Pico

Runs the real firmware on [rp2040js](https://github.com/wokwi/rp2040js), a simulated Pico. It presses
pretend switches, turns pretend knobs and checks the MIDI that comes out of the USB port.

1. `npm install` here
2. Save [bootrom.ts](https://github.com/wokwi/rp2040js/blob/main/demo/bootrom.ts) here
3. In `firmware/panel`: `cargo build --release`, then turn the result into a flat file with
   `llvm-objcopy -O binary target/thumbv6m-none-eabi/release/panel simulate/panel.bin`
   (it comes with `rustup component add llvm-tools`)
4. `node simulate.mjs panel.bin`

It can't show loose wires, bouncing of real switches, or whether the lights accept 3.3 V data.
