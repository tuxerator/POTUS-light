#![no_std]
#![no_main]

use arduino_hal::{Spi, spi};
use effects::{running_light::RunningLight, Effect};
use panic_halt as _;

use ws2812_spi as ws2812;

use crate::ws2812::Ws2812;

use smart_leds::{SmartLedsWrite, RGB8};

mod effects;
mod utils;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    // let pins = arduino_hal::hal::Pins::new(dp.PORTA,dp.PORTB, dp.PORTC, dp.PORTD, dp.PORTE, dp.PORTF, dp.PORTG, dp.PORTH, dp.PORTJ, dp.PORTK, dp.PORTL);
    let pins = arduino_hal::pins!(dp);

    let (spi,_) = Spi::new(
        dp.SPI,
        pins.d52.into_output(),
        pins.d51.into_output(),
        pins.d50.into_pull_up_input(),
        pins.d53.into_output(),
        spi::Settings::default()
    );

    const NUM_LEDS: usize = 60;
    
    let mut ws = Ws2812::new(spi);
    let mut data = [RGB8::default(); NUM_LEDS];
    let mut running_light = RunningLight::new(ws, &mut data, NUM_LEDS, 4, RGB8::new(255, 0, 0));
    loop {
        running_light.run(5);
    }

}

trait Abs {
    fn abs(self) -> Self;
}

impl Abs for f32 {
    fn abs(self) -> Self {
        if self < 0.0 {
            -self
        } else {
            self
        }
    }
}
