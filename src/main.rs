#![no_std]
#![no_main]

use arduino_hal::{prelude::_unwrap_infallible_UnwrapInfallible, spi, Spi};
use effects::{rainbow::Rainbow, running_light::RunningLight, Effect, Engine};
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

    let mut serial = arduino_hal::default_serial!(dp, pins, 57600);

    let (spi,_) = Spi::new(
        dp.SPI,
        pins.d52.into_output(),
        pins.d51.into_output(),
        pins.d50.into_pull_up_input(),
        pins.d53.into_output(),
        spi::Settings::default()
    );

    const NUM_LEDS: usize = 93;
    
    let ws = Ws2812::new(spi);
    let mut effect_engine: Engine< Ws2812<Spi>,NUM_LEDS> = effects::Engine::new(ws, effects::Settings { speed: 1});

    let mut running_light = RunningLight::new();
    let mut rainbow = Rainbow::new();
        effect_engine.apply_effect(&mut rainbow);
    loop {
        effect_engine.apply_effect(&mut running_light);
        effect_engine.show();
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
