#![no_main]
#![no_std]

extern crate panic_halt as _;

use cortex_m_rt::entry;

#[cfg(feature = "board")]
use embedded_hal::digital::OutputPin;
#[cfg(feature = "board")]
use microbit::Board;

#[cfg(feature = "board")]
#[entry]
fn main() -> ! {
    let mut board = Board::take().unwrap();
    board.display_pins.col1.set_low().unwrap();
    board.display_pins.row1.set_high().unwrap();
    
    loop {}
}

#[cfg(not(feature = "board"))]
#[entry]
fn main() -> ! {
    loop {}
}
