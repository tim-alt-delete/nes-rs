// main.rs
mod memory_bus;
mod cpu;
mod ppu;
mod cartridge;
mod opcodes;

use memory_bus::MemoryBus;
use cpu::Cpu;
use ppu::Ppu;

// pub fn load_rom_into_bus(path: &str, bus: &mut MemoryBus) -> Result<(), String> {
//     let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
//     let mut data = Vec::new();
//     f.read_to_end(&mut data).map_err(|e| e.to_string())?;

//     // parse iNES header (16 bytes) and compute offset...
//     // extract prg_rom Vec<u8> from data
//     let prg_rom: Vec<u8> = /* parsed from data */;

//     // attach mapper to bus here
//     bus.cartridge = Some(Box::new(Mapper0::new(prg_rom)));

//     Ok(())
// }

fn main() -> Result<(), String> {
    let mut bus = MemoryBus::new();
    //load_rom_into_bus("game.nes", &mut bus)?;
    let mut cpu = Cpu::new();
    let mut ppu = Ppu::new();

    // Example: place a simple program in RAM: LDA #$42; NOP; NOP
    // bus.write(0x8000, 0xA9); // LDA immediate
    // bus.write(0x8001, 0x42);
    // bus.write(0x8002, 0xEA); // NOP
    // bus.write(0x8003, 0xEA);

    // // set reset vector to 0x8000
    // bus.write(0xFFFC, 0x00);
    // bus.write(0xFFFD, 0x80);

    loop {
        cpu.step(&mut bus);
        ppu.step(&mut bus);
        // handle timing / APU / interrupts / DMA in this loop
        break; // remove in real loop
    }
    Ok(())
}

mod tests {
    use super::cpu::Cpu;
    use super::memory_bus::MemoryBus;
    use super::ppu::Ppu;

    #[test]
    fn test_run_program() {

    }
}