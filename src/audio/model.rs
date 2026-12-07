use std::sync::{Arc, atomic::AtomicU32};

#[derive(Clone, Debug)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub selected: bool,
    pub volume: f32,
    pub volume_bits: Arc<AtomicU32>,
    pub manual_delay_ms: i32,
    pub device_type: String,
}

#[derive(Clone, Debug, Default)]
pub struct AudioStatus {
    pub running: bool,
    pub message: String,
}
