#![no_std]
#![no_main]

use core::panic::PanicInfo;

mod vga_buffer;

/// This function called on panic.
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);

    loop {}
}

/// Overwrite the OS system entrypoint
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello World{}", "!");

    loop {}
}
