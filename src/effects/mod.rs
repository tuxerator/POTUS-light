use arduino_hal::Spi;
use ws2812_spi::Ws2812;

pub mod running_light;
pub (crate) trait Effect {
    /// Run the effect
    fn run(&mut self, speed: u16);
}
