use core::{fmt::Debug, ops::Range};

use arduino_hal::{delay_ms, Spi};
use smart_leds::{SmartLedsWrite, RGB8};

pub mod running_light;
pub mod rainbow;

pub struct Engine< T, const NUM_LEDS: usize>
    where 
        T: SmartLedsWrite,
        T::Color: Copy + Default,
        T::Error: Debug,
    {
    led_driver: T,
    data: [<T as SmartLedsWrite>::Color; NUM_LEDS],
    settings: Settings,
}

impl<T, const NUM_LEDS: usize> Engine<T, NUM_LEDS> 
where
    T: SmartLedsWrite,
    T::Color: Copy + Default,
    T::Error: Debug,
{
    pub fn new(led_driver: T, settings: Settings) -> Self {
        Engine { led_driver, data: [T::Color::default(); NUM_LEDS],  settings }
    }

    pub fn show(&mut self) {
        self.led_driver.write(self.data.iter().cloned()).unwrap();
        delay_ms(1000 / (10 * self.settings.speed));
    }

    pub fn set_color(&mut self, color: T::Color, leds: Range<usize>) {
        for led in leds {
            self.data[led] = color;
        }
    }

    pub fn apply_effect(&mut self, effect: &mut impl Effect<T::Color, NUM_LEDS>) {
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
