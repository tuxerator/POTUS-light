use arduino_hal::{delay_ms, Spi};
use smart_leds::{RGB8, SmartLedsWrite};
use ws2812_spi::Ws2812;

use super::Effect;

pub struct RunningLight {
}

impl RunningLight {
    pub fn new() -> Self {
        RunningLight {  }
    }
}

impl<T, const NUM_LEDS: usize> Effect<T, NUM_LEDS> for RunningLight
where
    T: Copy + Default,
{
    fn next(&mut self, data: &mut [T; NUM_LEDS]) {
        data.rotate_right(1);
    }
}
