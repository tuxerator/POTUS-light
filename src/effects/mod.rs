use core::{fmt::Debug, ops::Range};

use arduino_hal::{delay_ms, Spi};
use smart_leds::{SmartLedsWrite, RGB8};

pub mod running_light;
pub mod rainbow;
pub mod milk_pump;

pub struct Engine< T, C, const NUM_LEDS: usize>
    where 
        T: SmartLedsWrite,
        T::Color: Copy + Default,
        T::Error: Debug,
        C: Into<T::Color> + Copy + Default,
    {
    led_driver: T,
    data: [C; NUM_LEDS],
    settings: Settings,
}

impl<T, C, const NUM_LEDS: usize> Engine<T, C, NUM_LEDS> 
where
    T: SmartLedsWrite,
    T::Color: Copy + Default,
    T::Error: Debug,
    C: Into<T::Color> + Copy + Default,
{
    pub fn new(led_driver: T, settings: Settings) -> Self {
        Engine { led_driver, data: [C::default(); NUM_LEDS],  settings }
    }

    pub fn show(&mut self) {
        let rgb = self.data.clone().map(|v| v.into());
        self.led_driver.write(rgb.into_iter()).unwrap();
        delay_ms(1000 / (10 * self.settings.speed));
    }

    pub fn set_color(&mut self, color: C) {
        for led in 0..NUM_LEDS {
            self.data[led] = color;
        }
    }

    pub fn apply_effect(&mut self, effect: &mut impl Effect<C, NUM_LEDS>) {
        effect.next(&mut self.data);
    }
}

pub struct Settings {
    pub speed: u16,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            speed: 10,
        }
    }
}

pub (crate) trait Effect<C: Copy + Default, const NUM_LEDS: usize> {
    /// Run the effect
    fn next(&mut self, data: &mut [C; NUM_LEDS]);
}
