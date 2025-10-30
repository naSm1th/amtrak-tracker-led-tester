use apa102_spi::{Apa102Pixel, Apa102Writer, PixelOrder, RGB8, SmartLedsWrite, u5};
use clap::Parser;
use linux_embedded_hal::SpidevBus;
use std::path::PathBuf;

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

    let spi = SpidevBus::open(cli_args.path).unwrap();
    // You only need to specify MOSI and clock pins for your SPI peripheral.
    // APA102 LEDs do not send data over MISO and do not have a CS pin.
    // let spi = get_spi_peripheral_from_your_hal;
    let mut led_strip = Apa102Writer::new(spi, cli_args.num_leds, PixelOrder::default());

    // Specify pixel values as 8 bit RGB + 5 bit brightness
    let led_buffer = [Apa102Pixel {
        red: 255,
        green: 0,
        blue: 0,
        brightness: u5::new(1),
    }];
    led_strip.write(led_buffer);

    // Specify pixel values with 8 bit RGB values
    let led_buffer_rgb = [RGB8 { r: 255, g: 0, b: 0 }];
    // Brightness is set to maximum value (31) in `impl From<RGB8> for Apa102Pixel`
    led_strip.write(led_buffer_rgb);

    // Convert RGB8 + 8 bit brightness into Apa102Pixels
    // using FastLED's pseudo-13-bit gamma correction algorithm.
    led_strip.write(led_buffer_rgb.map(|p| Apa102Pixel::from_rgb8_with_brightness(p, 255, None)));
}
