use core::{f32::consts::PI, fmt::Debug};

use crate::color::Hsv;

use super::Effect;

pub struct MilkPump {
    color: Hsv,
    size: usize,
    amount: usize,
}

impl MilkPump {
    pub fn new(color: Hsv, size: usize, amount: usize) -> Self {
        Self { color, size, amount }
    }
}

impl<const NUM_LEDS: usize> Effect<Hsv, NUM_LEDS> for MilkPump {
    fn next(&mut self, data: &mut [Hsv; NUM_LEDS]) {
        data.fill(Hsv::default());
        let offset = NUM_LEDS / self.amount;
        let slope = (PI / 2.0) / (self.size as f32);
        for i in 0..self.size {
            for j in 0..self.amount {
                self.color.brighten(- micromath::F32Ext::cos((slope * (i as f32)) + (PI / 2.0)));
                data[i + (j * offset)] = self.color;
            }
        }
    }
}
