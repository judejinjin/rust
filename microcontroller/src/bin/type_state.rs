#![no_std]
#![no_main]

#[cfg(all(feature = "hal", feature = "pac"))]
use nrf52833_hal::{
    gpio::{
        p0::{self, P0_01, P0_02, P0_03},
        {Disconnected, Floating, Input, Level, OpenDrainConfig, Output, OpenDrain, PushPull}
    },
    pac::Peripherals,
};

#[cfg(all(feature = "hal", feature = "pac"))]
use embedded_hal::digital::{InputPin, OutputPin};

use cortex_m_rt::entry;
use panic_halt as _;

#[cfg(all(feature = "hal", feature = "pac"))]
#[entry]
fn main() -> ! {
    let p = Peripherals::take().unwrap();
    let gpio0 = p0::Parts::new(p.P0);

    let pin: P0_01<Disconnected> = gpio0.p0_01;

    // let gpio0_01_again = gpio0.p0_01; // Error, moved.
    let mut pin_input: P0_01<Input<Floating>> = pin.into_floating_input();
    if pin_input.is_high().unwrap() {
        // ...
    }
    let mut pin_output: P0_01<Output<OpenDrain>> = pin_input
        .into_open_drain_output(OpenDrainConfig::Disconnect0Standard1, Level::Low);
    pin_output.set_high().unwrap();
    // pin_input.is_high(); // Error, moved.

    let _pin2: P0_02<Output<OpenDrain>> = gpio0
        .p0_02
        .into_open_drain_output(OpenDrainConfig::Disconnect0Standard1, Level::Low);
    let _pin3: P0_03<Output<PushPull>> =
        gpio0.p0_03.into_push_pull_output(Level::Low);

    loop {}
}

#[cfg(not(all(feature = "hal", feature = "pac")))]
#[entry]
fn main() -> ! {
    loop {}
}