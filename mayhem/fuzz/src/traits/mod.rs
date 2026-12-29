// The rak811 sources `use crate::traits::lora::*` for QoS/LoraRegion/LoraMode/ResetMode/Port. Upstream
// moved those types out of device/src/traits/lora/types.rs in commit 9ad6042a ("refactor: extract bsps")
// and left the rak811 driver behind, so lora_types.rs is that file as of 9ad6042a^ (verbatim).
#[path = "lora_types.rs"]
mod types;

pub mod lora {
    pub use super::types::*;
}
