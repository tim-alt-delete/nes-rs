// ppu.rs (stub showing use of bus)
use crate::memory_bus::MemoryBus;

pub struct Ppu { /* PPU state */ }

impl Ppu {
    pub fn new() -> Self { Self {} }

    pub fn step(&mut self, _bus: &mut MemoryBus) {
        // read/write VRAM/PPU registers through bus when implemented
    }
}
