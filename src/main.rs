#![no_std]
#![no_main]

use arduino_hal::{hal::spi};
use panic_halt as _;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    // let pins = arduino_hal::hal::Pins::new(dp.PORTB, dp.PORTC, dp.PORTD);

    // let (spi,_) = spi::Spi::new(dp.SPI, pins.pb5.into_output(), , pins.d2.into_pull_up_input(), pins.d3.into_output(), spi::Settings {
    //     clock: spi::SerialClockRate::OscfOver8,
    //     ..Default::default()
    // });

    /*
     * For examples (and inspiration), head to
     *
     *     https://github.com/Rahix/avr-hal/tree/main/examples
     *
     * NOTE: Not all examples were ported to all boards!  There is a good chance though, that code
     * for a different board can be adapted for yours.  The Arduino Uno currently has the most
     * examples available.
     */

    let mut led = pins.d13.into_output().downgrade();

    loop {
        led.toggle();
        arduino_hal::delay_ms(1000);
    }
}
