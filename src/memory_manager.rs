pub struct MemoryBus {
    ram2k: [u8; 0x800],
    // other regions: ppu, apu/io, cartridge/mapper, etc.
}

impl MemoryBus {
    pub fn new() -> Self {
        Self { ram2k: [0; 0x800] }
    }
    
    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            // 2KB internal RAM mirrored across 0x0000..=0x1FFF
            0x0000..=0x1FFF => {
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

    fn read_cartridge(&self, addr: u16) -> u8 {
        // Delegate to the mapper/cartridge implementation (PRG ROM/RAM banking)
        unimplemented!()
    }

    fn write_cartridge(&mut self, addr: u16, val: u8) {
        // Delegate mapper writes (bank switching, PRG RAM)
        unimplemented!()
    }
}
```