#![no_main]
#![no_std]

extern crate panic_halt as _;

use cortex_m_rt::entry;

#[cfg(all(feature = "hal", feature = "pac"))]
use embedded_hal::digital::OutputPin;
#[cfg(all(feature = "hal", feature = "pac"))]
use nrf52833_hal::gpio::{Level, p0};
#[cfg(all(feature = "hal", feature = "pac"))]
use nrf52833_hal::pac::Peripherals;

#[cfg(all(feature = "hal", feature = "pac"))]
#[entry]
fn main() -> ! {
    let p = Peripherals::take().unwrap();

    // Create HAL wrapper for GPIO port 0.
    let gpio0 = p0::Parts::new(p.P0);

    // Configure GPIO 0 pins 21 and 28 as push-pull outputs.
    let mut col1 = gpio0.p0_28.into_push_pull_output(Level::High);
    let mut row1 = gpio0.p0_21.into_push_pull_output(Level::Low);

    // Set pin 28 low and pin 21 high to turn the LED on.
    col1.set_low().unwrap();
    row1.set_high().unwrap();

    loop {}
}

#[cfg(not(all(feature = "hal", feature = "pac")))]
#[entry]
fn main() -> ! {
    loop {}
}
