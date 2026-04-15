mod macros;
mod cpu;
mod memory_manager;

use cpu::Cpu;
use MemoryBus;

fn main() {
    let mut bus = MemoryBus::new(...);
    let mut cpu = Cpu::new();
    //let mut ppu = Ppu::new();

    loop {
        cpu.step(&mut bus);      // CPU uses &mut MemoryBus
        ppu.step(&mut bus);      // PPU updates VRAM/regs via &mut MemoryBus
        // apu.step(&mut bus), timing, interrupts...
    }
}