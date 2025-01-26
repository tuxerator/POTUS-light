use smart_leds::{hsv::{hsv2rgb, Hsv}, RGB8};

use super::Effect;

pub struct Rainbow {
}

impl Rainbow {
    pub fn new() -> Self {
        Self {  }
    }
}


impl<const NUM_LEDS: usize> Effect<RGB8 ,NUM_LEDS> for Rainbow {
    fn next(&mut self, data: &mut [RGB8; NUM_LEDS]) {
        let mut hue = 40 as u8;
        for i in 0..NUM_LEDS {
            let rgb = hsv2rgb(Hsv { hue, sat: 255, val: 255});
            data[i] = rgb;
            hue = hue + (255 / (NUM_LEDS as u8));
        }
    }
}
