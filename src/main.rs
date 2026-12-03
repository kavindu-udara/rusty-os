#![no_std]
#![no_main]

use core::panic::PanicInfo;

/// This function called on panic.
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
