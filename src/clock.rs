// Central clock that advances CPU, PPU, APU, DMA, and Mapper in lockstep.
// Comments explain flow; implement details in your components.

pub struct Clock {
    pub cpu: Cpu,
    pub ppu: Ppu,
    pub apu: Apu,
    pub mapper: Box<dyn Mapper>,
    pub dma: Dma,
    pub cycles: u64, // global CPU cycle counter
}

impl Clock {
    /// Execute one CPU instruction and advance other components according to timing.
    pub fn tick_instruction(&mut self) {
        // Execute a single instruction; return number of CPU cycles that instruction consumed.
        // Cpu::step_instruction should update cpu registers, flags, memory, etc.,
        // but NOT advance PPU/APU/mapper/dma timing itself.
        let cpu_cycles = self.cpu.step_instruction(&mut *self.mapper, &mut self.dma) as usize;

        // Advance PPU: NES PPU runs at 3 PPU cycles per 1 CPU cycle.
        // We step the PPU once per PPU cycle to allow it to trigger NMI at the exact cycle.
        let ppu_cycles = cpu_cycles * 3;
        for _ in 0..ppu_cycles {
            self.ppu.step(); // one PPU cycle
            // if PPU requests NMI, signal it to CPU (e.g., set a flag the CPU polls on instruction boundary)
            if self.ppu.nmi_pending() {
                self.cpu.request_nmi();
            }
        }

        // Advance APU and Mapper by CPU cycles (many mappers/apu count CPU cycles)
        for _ in 0..cpu_cycles {
            self.apu.step();    // one APU tick per CPU cycle (approximate)
            self.mapper.step_cpu(); // mapper tick driven by CPU cycles (some mappers need this)
            // Handle DMA: if DMA is active it may steal cycles and perform memory transfers
            self.dma.step_cycle(&mut self.cpu, &mut *self.mapper, &mut self.ppu);
        }

        // Increment global cycle counter
        self.cycles = self.cycles.wrapping_add(cpu_cycles as u64);
    }

    /// Run for a target number of CPU cycles (useful for frame-stepping).
    pub fn run_cpu_cycles(&mut self, mut target_cpu_cycles: usize) {
        while target_cpu_cycles > 0 {
            let cpu_cycles = self.cpu.step_instruction(&mut *self.mapper, &mut self.dma) as usize;

            // advance PPU by 3 * cpu_cycles
            let ppu_cycles = cpu_cycles * 3;
            for _ in 0..ppu_cycles {
                self.ppu.step();
                if self.ppu.nmi_pending() {
                    self.cpu.request_nmi();
                }
            }

            for _ in 0..cpu_cycles {
                self.apu.step();
                self.mapper.step_cpu();
                self.dma.step_cycle(&mut self.cpu, &mut *self.mapper, &mut self.ppu);
            }

            self.cycles = self.cycles.wrapping_add(cpu_cycles as u64);
            target_cpu_cycles = target_cpu_cycles.saturating_sub(cpu_cycles);
        }
    }
}

// --- Stubs / trait outlines ---
// Implement these in your emulator with cycle-accurate behavior.

pub struct Cpu { /* registers, flags, pc, etc. */ }
impl Cpu {
    // Execute one instruction, update CPU state and memory. Return CPU cycle count for the instruction.
    // Should NOT itself advance PPU/APU/mapper timing.
    pub fn step_instruction(&mut self, mapper: &mut dyn Mapper, dma: &mut Dma) -> u8 {
        unimplemented!()
    }

    // Called by PPU/Clock when an NMI should be taken — implementation should queue/handle it at appropriate boundary.
    pub fn request_nmi(&mut self) {
        unimplemented!()
    }
}

pub struct Ppu { /* internal scanline/cycle state, vram, oam, etc. */ }
impl Ppu {
    // Advance one PPU cycle (fetches, sprite logic, rendering). May set nmi_pending().
    pub fn step(&mut self) {
        unimplemented!()
    }

    // Query whether an NMI has been requested (set during PPU stepping).
    pub fn nmi_pending(&self) -> bool {
        unimplemented!()
    }
}

pub struct Apu { /* audio channels/state */ }
impl Apu {
    // Advance one APU tick (approximate: often stepped per CPU cycle)
    pub fn step(&mut self) {
        unimplemented!()
    }
}

pub trait Mapper {
    // Called once per CPU cycle (some mappers count CPU cycles for IRQs).
    fn step_cpu(&mut self);

    // Mapper read/write handlers for CPU memory accesses (PRG ROM/RAM).
    fn cpu_read(&self, addr: u16) -> u8;
    fn cpu_write(&mut self, addr: u16, val: u8);
}

pub struct Dma { /* OAM DMA state: active, page, offset, cycles remaining */ }
impl Dma {
    // Perform one DMA-related cycle. If DMA is active, this will perform the memory read/write
    // and account for cycle stealing rules (513/514 cycles on the NES OAM DMA).
    pub fn step_cycle(&mut self, cpu: &mut Cpu, mapper: &mut dyn Mapper, ppu: &mut Ppu) {
        unimplemented!()
    }
}
