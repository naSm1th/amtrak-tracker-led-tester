use apa102_spi::{Apa102Pixel, Apa102Writer, PixelOrder, SmartLedsWrite, u5};
use clap::Parser;
use linux_embedded_hal::SpidevBus;
use smart_led_effects::{strip, strip::EffectIterator};
use std::{path::PathBuf, thread, time::Duration};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// The path to the spidev node (something like "/dev/spidev1.0")
    path: PathBuf,
    /// The number of LEDs on the string
    num_leds: usize,
}

fn main() {
    let cli_args = Args::parse();

    // open the LED strip (over the SPI bus)
    let spi = SpidevBus::open(cli_args.path).unwrap();
    let mut led_strip = Apa102Writer::new(spi, cli_args.num_leds, PixelOrder::default());

    // this is the effect we're going to use
    let mut effect = strip::Rainbow::new(cli_args.num_leds, None);

    loop {
        // get current effect values
        let led_buffer: Vec<Apa102Pixel> = effect.next().unwrap().iter().map(|value| {Apa102Pixel{red : value.red, green : value.green, blue: value.blue, brightness: u5::MAX}}).collect();
        // write values to strip
        led_strip.write(led_buffer).expect("Failed to write LED data");
        // wait for next step in effect
        thread::sleep(Duration::from_millis(10));
    }
}
