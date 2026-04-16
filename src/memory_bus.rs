pub struct MemoryBus {
    /// * Zero Page $0000 - $00FF
    /// * Stack     $0100 - $01FF (with wrapping)
    /// * RAM       $0200 - $07FF (2 KiB)
    /// $0000-$07FF are mirrored three times at $0800-$1FFF. This means that, for example, any
    /// data written to $0000 will also be written to $0800, $1000 and $1800.
    ram2k: [u8; 0x800],
    pub cartridge: Option<Box<dyn Cartridge>>, // trait object
    // other regions: ppu, apu/io, cartridge/mapper, etc.
}

impl MemoryBus {
    pub fn new() -> Self {
        Self { 
            ram2k: [0; 0x800],
            cartridge: None,
         }
    }

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            // 2KB internal RAM mirrored across 0x0000..=0x1FFF
            // map reads from other regions to the primary copy
            0x0000..=0x1FFF => {
                // Works because 0x0800 is a power of two; 
                // (x & (n-1)) == (x % n) for n power-of-two.
                // example: 1111 (d15) mod 4 == 1111 & 0011 == 3
                let idx = (addr as usize) & 0x07FF; // mirror mask
                self.ram2k[idx]
            }
            // PPU registers mirrored every 8 bytes across 0x2000..=0x3FFF
            0x2000..=0x3FFF => {
                let reg = 0x2000 + ((addr - 0x2000) % 8);
                self.read_ppu_register(reg)
            }
            // APU / IO registers
            0x4000..=0x4017 => self.read_io(addr),
            // Cartridge / mapper space
            0x4020..=0xFFFF => self.read_cartridge(addr),
            _ => 0,
        }
    }

    pub fn write(&mut self, addr: u16, val: u8) {
        match addr {
            // 2KB internal RAM mirrored across 0x0000..=0x1FFF
            0x0000..=0x1FFF => {
                let idx = (addr as usize) & 0x07FF; // mirror mask
                self.ram2k[idx] = val;
            }
            // PPU registers mirrored every 8 bytes across 0x2000..=0x3FFF
            0x2000..=0x3FFF => {
                let reg = 0x2000 + ((addr - 0x2000) % 8);
                self.write_ppu_register(reg, val);
            }
            // APU / IO registers
            0x4000..=0x4017 => self.write_io(addr, val),
            // Cartridge / mapper space
            0x4020..=0xFFFF => self.write_cartridge(addr, val),
            _ => {}
        }
    }

    fn read_cartridge(&self, addr: u16) -> u8 {
        if let Some(ref cart) = self.cartridge {
            cart.read_prg(addr)
        } else {
            0
        }
    }

    fn write_cartridge(&mut self, addr: u16, val: u8) {
        if let Some(ref mut cart) = self.cartridge {
            cart.write_prg(addr, val);
        }
    }

    // Helper stubs below — implement per your emulator's components.

    fn read_ppu_register(&self, reg_addr: u16) -> u8 {
        // Translate/reg-access logic for PPU registers (0x2000..=0x2007)
        unimplemented!()
    }

    fn write_ppu_register(&self, reg_addr: u16, val: u8) {
        // Handle writes to PPU registers (e.g., PPUCTRL, PPUMASK, OAMDMA, etc.)
        unimplemented!()
    }

    fn read_io(&self, addr: u16) -> u8 {
        // APU, controllers, and other IO reads
        unimplemented!()
    }

    fn write_io(&mut self, addr: u16, val: u8) {
        // APU, controllers, and other IO writes
        unimplemented!()
    }
}

pub trait Cartridge {
    fn read_prg(&self, addr: u16) -> u8;
    fn write_prg(&mut self, addr: u16, val: u8);
}

pub struct Mapper0 {
    prg: Vec<u8>,
    prg_ram: Vec<u8>, // optional PRG RAM (0x2000 = 8KB) or empty if unused
}

impl Mapper0 {
    pub fn new(prg: Vec<u8>) -> Self {
        Self { prg, prg_ram: vec![0; 0x2000] }
    }
}

impl Cartridge for Mapper0 {
    fn read_prg(&self, addr: u16) -> u8 {
        match addr {
            0x6000..=0x7FFF => {
                let idx = (addr - 0x6000) as usize;
                self.prg_ram[idx]
            }
            0x8000..=0xFFFF => {
                let prg_size = self.prg.len();
                if prg_size == 0x4000 {
                    // 16KB PRG mirrored
                    let idx = (addr as usize - 0x8000) & 0x3FFF;
                    self.prg[idx]
                } else {
                    // 32KB PRG direct
                    let idx = (addr as usize - 0x8000) & (prg_size - 1);
                    self.prg[idx]
                }
            }
            _ => 0,
        }
    }

    fn write_prg(&mut self, addr: u16, val: u8) {
        if (0x6000..=0x7FFF).contains(&addr) {
            let idx = (addr - 0x6000) as usize;
            self.prg_ram[idx] = val;
        }
        // writes to 0x8000..=0xFFFF ignored for NROM
    }
}
