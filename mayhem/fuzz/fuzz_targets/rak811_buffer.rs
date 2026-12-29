#![no_main]

use drogue_device_mayhem::rak811::{Buffer, Response};
use libfuzzer_sys::fuzz_target;

// Mirrors how Rak811Modem uses Buffer: the UART bytes are written one at a time until the
// buffer is full, then parse() is called repeatedly until it yields nothing more.
fuzz_target!(|data: &[u8]| {
    let mut buf = Buffer::new();
    for b in data {
        if buf.write(*b).is_err() {
            break;
        }
    }
    loop {
        match buf.parse() {
            Ok(Response::None) | Err(()) => break,
            Ok(_) => {}
        }
    }
});
