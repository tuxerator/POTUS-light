use core::cmp::max;

use smart_leds::RGB8;

use crate::Abs;


#[derive(Clone, Copy)]
pub struct Hsv {
    hue: f32,
    saturation: f32,
    value: f32,
}

impl Hsv {
    pub fn new(hue: f32, saturation: f32, value: f32) -> Self {
        Self { hue, saturation, value }
    }

    /// Change hue angel by `value`
    pub fn shift(&mut self, value: f32) {
        self.hue = self.hue + value % 1.0;
    }


    pub fn brighten(&mut self, value: f32) {
        self.value = (self.value + value).clamp(0.0, 1.0);
    }

    pub fn saturate(&mut self, value: f32) {
        self.saturation = (self.saturation + value).clamp(0.0, 1.0);
    }
}

impl Default for Hsv {
    fn default() -> Self {
        Self { hue: 0.0, saturation: 0.0, value: 0.0 }
    }
}

impl Into<RGB8> for Hsv {
    fn into(self) -> RGB8 {
    let c = self.value * self.saturation;
    let x = c * (1.0 - ((self.hue * 6.0) % 2.0 - 1.0).abs());
    let m = self.value - c;

    let (r, g, b) = if self.hue < 1.0 / 6.0 {
        (c, x, 0.0)
    } else if self.hue < 2.0 / 6.0 {
        (x, c, 0.0)
    } else if self.hue < 3.0 / 6.0 {
        (0.0, c, x)
    } else if self.hue < 4.0 / 6.0 {
        (0.0, x, c)
    } else if self.hue < 5.0 / 6.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    RGB8::new(
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    )
    }
}


