// Mirrors the module root of device/src/drivers/lora/rak811/mod.rs, minus the Rak811Modem
// (async UART/GPIO glue that takes no untrusted bytes itself; it only feeds `Buffer`).
#[path = "../../../../device/src/drivers/lora/rak811/buffer.rs"]
mod buffer;
#[path = "../../../../device/src/drivers/lora/rak811/parser.rs"]
mod parser;
#[path = "../../../../device/src/drivers/lora/rak811/protocol.rs"]
mod protocol;

use crate::traits::lora::*; // as upstream rak811/mod.rs does; child modules see it via super::
pub use buffer::*;
pub use protocol::*;

// Same value as `RECV_BUFFER_LEN` in upstream's rak811/mod.rs.
pub(crate) const RECV_BUFFER_LEN: usize = 256;
