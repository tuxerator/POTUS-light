use arduino_hal::{delay_ms, Spi};
use smart_leds::{RGB8, SmartLedsWrite};
use ws2812_spi::Ws2812;

use super::Effect;

pub struct RunningLight<'a> {
    ws: Ws2812<Spi>,
    data: &'a mut [RGB8],
    num_leds: usize,
    color: RGB8,
    batch: usize,
    pos: usize,
}

impl<'a> RunningLight<'a> {
    pub fn new(ws: Ws2812<Spi>,data: &'a mut [RGB8], num_leds: usize, batch: usize, color: RGB8) -> Self {
        data.fill(RGB8::default());
        for i in 0..batch {
            data[i] = color
        }
        let pos = 0;
        Self { ws, data, num_leds, color, batch, pos }
    }
}


impl<'a> Effect for RunningLight<'a> {
    fn run(&mut self, speed: u16) {
        self.data.rotate_left(1);
        self.ws.write(self.data.iter().cloned()).unwrap();
        delay_ms(1000 / (10 * speed));
    }
}
