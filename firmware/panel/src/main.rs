//! Reads the keys, pads, knobs and buttons, and is a USB MIDI keyboard.
//!
//! Which pin goes where is in `docs/hardware.md`.

#![no_std]
#![no_main]
// Embassy's own start code uses the spawner.
#![allow(clippy::used_underscore_binding)]

use deck_panel::{KNOBS, Message, NAME, PADS, Panel, SCANS};
use embassy_executor::Spawner;
use embassy_futures::join::join4;
use embassy_rp::gpio::{Input, Level, Output, Pull};
use embassy_rp::peripherals::{DMA_CH0, PIO0, USB};
use embassy_rp::pio::{self, Pio};
use embassy_rp::pio_programs::ws2812::{Grb, PioWs2812, PioWs2812Program};
use embassy_rp::{bind_interrupts, dma, usb};
use embassy_sync::blocking_mutex::raw::NoopRawMutex;
use embassy_sync::channel::Channel;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Ticker, Timer, with_timeout};
use embassy_usb::class::midi::MidiClass;
use panic_reset as _;
use smart_leds::RGB8;

bind_interrupts!(struct Irqs {
    USBCTRL_IRQ => usb::InterruptHandler<USB>;
    PIO0_IRQ_0 => pio::InterruptHandler<PIO0>;
    DMA_IRQ_0 => dma::InterruptHandler<DMA_CH0>;
});

const WAITING: usize = 64;
/// How long a row needs before its columns can be read.
const SETTLE: Duration = Duration::from_micros(5);
/// A computer that does not listen must not stop the panel.
const PATIENCE: Duration = Duration::from_millis(20);
const ALL_NOTES_OFF: [Message; 2] = [[0xB0, 123, 0], [0xB9, 123, 0]];
/// For trying things out. A product for sale needs numbers of its own.
const USB_NUMBERS: (u16, u16) = (0xc0de, 0xcafe);

const RESTING: RGB8 = RGB8::new(2, 1, 0);
const PRESSED: RGB8 = RGB8::new(60, 25, 5);

fn packet([status, first, second]: Message) -> [u8; 4] {
    [status >> 4, status, first, second]
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(embassy_rp::config::Config::default());

    let mut rows = [
        Output::new(p.PIN_0, Level::High),
        Output::new(p.PIN_1, Level::High),
        Output::new(p.PIN_2, Level::High),
        Output::new(p.PIN_3, Level::High),
        Output::new(p.PIN_4, Level::High),
        Output::new(p.PIN_5, Level::High),
        Output::new(p.PIN_28, Level::High),
    ];
    let columns = [
        Input::new(p.PIN_6, Pull::Up),
        Input::new(p.PIN_7, Pull::Up),
        Input::new(p.PIN_8, Pull::Up),
        Input::new(p.PIN_9, Pull::Up),
        Input::new(p.PIN_10, Pull::Up),
        Input::new(p.PIN_11, Pull::Up),
        Input::new(p.PIN_12, Pull::Up),
        Input::new(p.PIN_13, Pull::Up),
    ];
    let knobs: [[Input; 2]; KNOBS] = [
        [
            Input::new(p.PIN_14, Pull::Up),
            Input::new(p.PIN_15, Pull::Up),
        ],
        [
            Input::new(p.PIN_16, Pull::Up),
            Input::new(p.PIN_17, Pull::Up),
        ],
        [
            Input::new(p.PIN_18, Pull::Up),
            Input::new(p.PIN_19, Pull::Up),
        ],
        [
            Input::new(p.PIN_20, Pull::Up),
            Input::new(p.PIN_21, Pull::Up),
        ],
        [
            Input::new(p.PIN_26, Pull::Up),
            Input::new(p.PIN_27, Pull::Up),
        ],
    ];

    let Pio {
        mut common, sm0, ..
    } = Pio::new(p.PIO0, Irqs);
    let program = PioWs2812Program::new(&mut common);
    let mut lights: PioWs2812<'_, PIO0, 0, PADS, Grb> =
        PioWs2812::new(&mut common, sm0, p.DMA_CH0, Irqs, p.PIN_22, &program);

    let mut config = embassy_usb::Config::new(USB_NUMBERS.0, USB_NUMBERS.1);
    config.manufacturer = Some("Paradiso");
    config.product = Some(NAME);
    config.serial_number = Some("1");
    config.max_power = 250;
    let mut about = [0; 256];
    let mut bos = [0; 256];
    let mut control = [0; 64];
    let mut builder = embassy_usb::Builder::new(
        usb::Driver::new(p.USB, Irqs),
        config,
        &mut about,
        &mut bos,
        &mut [],
        &mut control,
    );
    let mut midi = MidiClass::new(&mut builder, 1, 1, 64);
    let mut device = builder.build();

    let messages = Channel::<NoopRawMutex, Message, WAITING>::new();
    let shown = Signal::<NoopRawMutex, [bool; PADS]>::new();

    let scan = async {
        let mut panel = Panel::default();
        let mut before = [false; PADS];
        let mut ticker = Ticker::every(Duration::from_hz(SCANS));
        loop {
            let mut down = 0_u64;
            for (at, row) in rows.iter_mut().enumerate() {
                row.set_low();
                // Too short for the timer to be worth it.
                embassy_time::block_for(SETTLE);
                for (column, input) in columns.iter().enumerate() {
                    down |= u64::from(input.is_low()) << (at * columns.len() + column);
                }
                row.set_high();
            }
            let turned = knobs
                .each_ref()
                .map(|[a, b]| u8::from(a.is_high()) << 1 | u8::from(b.is_high()));
            panel.scan(down, turned, |message| {
                let _ = messages.try_send(message);
            });
            let now = core::array::from_fn(|pad| panel.pad_is_down(pad));
            if now != before {
                shown.signal(now);
                before = now;
            }
            ticker.next().await;
        }
    };

    let send = async {
        loop {
            midi.wait_connection().await;
            messages.clear();
            for message in ALL_NOTES_OFF {
                let _ = with_timeout(PATIENCE, midi.write_packet(&packet(message))).await;
            }
            loop {
                let message = messages.receive().await;
                // An error means the cable is out. Nobody listening is not an error.
                if let Ok(Err(_)) =
                    with_timeout(PATIENCE, midi.write_packet(&packet(message))).await
                {
                    break;
                }
            }
        }
    };

    let glow = async {
        // The lights need a moment after the power comes on.
        Timer::after_millis(50).await;
        lights.write(&[RESTING; PADS]).await;
        loop {
            let pads = shown.wait().await;
            let colours = pads.map(|down| if down { PRESSED } else { RESTING });
            lights.write(&colours).await;
        }
    };

    join4(device.run(), scan, send, glow).await;
}
