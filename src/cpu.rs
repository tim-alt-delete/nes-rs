use crate::memory_bus::{self, MemoryBus};
use crate::opcodes::{AddrMode, Instruction, decode};
use::std::fs::File;
use::std::io::Read;

/// The 6502 is a little endian processor which means that addresses are stored in memory 
/// least significant byte first, for example the address $1234 would be stored in memory as
/// $34 at memory location x and $12 at memory location (x + 1).
pub struct Cpu {
    /// Accumulator register is used in arithmetic operations.
    a: u8,
    /// 7-bit Process Status Register.
    /// * n = Negative
    /// * v = Overflow
    /// * b = Break
    /// * d = Decimal
    /// * i = Interrupt disable
    /// * z = Zero
    /// * c = Carry
    /// <table>
    ///     <tr>
    ///         <td>7</td>
    ///         <td>6</td>
    ///         <td>5</td>
    ///         <td>4</td>
    ///         <td>3</td>
    ///         <td>2</td>
    ///         <td>1</td>
    ///         <td>0</td>
    ///     </tr>
    ///     <tr>
    ///         <td>n</td>
    ///         <td>v</td>
    ///         <td></td>
    ///         <td>b</td>
    ///         <td>d</td>
    ///         <td>i</td>
    ///         <td>z</td>
    ///         <td>c</td>
    ///     </tr>
    /// </table>
    p: u8,
    /// Program Counter
    pc: u16,
    /// Stack Pointer
    /// $0100 - $01FF (with wrapping)
    /// Stack starts at $01FF and is decremented down.
    s: u8,
    /// Index X register.
    /// X can get/set the stack pointer.
    x: u8,
    /// Index Y. Y **does not** get/set the stack pointer.
    y: u8,
}

// Interrupts
// The NES has three different types of interrupt, NMI, IRQ and reset.

impl Cpu {
    /// Constructor
    pub fn new() -> Self {
        Cpu {
            a: 0,
            p: 0,
            pc: 0, 
            s: 0xFF, // start at top of stack
            x: 0,
            y: 0,
        }
    }

    pub fn step(&mut self, bus: &mut MemoryBus) {
        let opcode = self.fetch_byte(bus);
        let (instruction, addr_mode) = decode(opcode).expect("failed to unwrap opcode in cpu::step");
        self.execute(bus, instruction, addr_mode);
    }

    fn fetch_byte(&mut self, bus: &MemoryBus) -> u8 {
        let b = bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        b
    }

    fn fetch_word(&mut self, bus: &mut MemoryBus) -> u16 {
        let lo = self.fetch_byte(bus) as u16;
        let hi = self.fetch_byte(bus) as u16;
        (hi << 8) | lo
    }

    fn push(&mut self, bus: &mut MemoryBus, val: u8) {
        let addr = 0x0100u16.wrapping_add(self.s as u16);
        bus.write(addr, val);
        self.s = self.s.wrapping_sub(1);
    }

    fn pop(&mut self, bus: &mut MemoryBus) -> u8 {
        self.s = self.s.wrapping_add(1);
        let addr = 0x0100u16.wrapping_add(self.s as u16);
        bus.read(addr)
    }

    fn update_zero_neg(&mut self, v: u8) {
        // set: p |= 0xNM
        // clear: p &= !0xNM
        // set zero bit
        if v == 0 { self.p |= 0x02 } else { self.p &= !0x02 }
        // set negative bit
        if (v & 0x80) != 0 { self.p |= 0x80 } else { self.p &= !0x80 }
    }

    pub fn initialize(&mut self) {
        todo!();
        //self._load_rom();
    }

    // fn _load_rom(&mut self) {
    //     let mut args = std::env::args();
    //     args.next();
    //     let rom_path = args.next();

    //     match rom_path {
    //         Some(path) => self._load_rom_from_path(&path),
    //         None => panic!("Could not load ROM file"), //(),
    //     }
    // }

    // fn _load_rom_from_path(&mut self, path: &str, bus: &mut MemoryBus) {
    //     let mut file = File::open(path).expect("Error when opening ROM");
    //     // read from bus instead
    //     bus.write(0x0200)
    //     file.read(bus.write(0x0200));
    //         .expect("Error when reading ROM");
    // }

    fn execute(&mut self, bus: &mut MemoryBus, instruction: Instruction, addr_mode: AddrMode) -> Option<(u16)> {
    // if an instruction needs an operand, read it here based on addr_mode
    let maybe_operand: Option<u8> = match addr_mode {
        AddrMode::Implied => None,
        AddrMode::Accumulator => None,
        AddrMode::Immediate => {
            // Peek next memory address for operand
            let v = bus.read(self.pc + 1);
            Some(v)
        }
        AddrMode::ZeroPage => {
            let addr = bus.read(self.pc.wrapping_add(1)) as usize;
            Some(bus.read(self.pc))
        }
        AddrMode::Absolute => {
            let lo = bus.read(self.pc.wrapping_add(1)) as u16;
            let hi = bus.read(self.pc.wrapping_add(2)) as u16;
            let addr = (hi << 8) | lo;
            Some(bus.read(addr))
        }
        _ => panic!("Invalid Address Mode in self.rs:execute()"),
    };

    match instruction {
        // Implied Instruction
        Instruction::Nop => {
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::SetCarry => {
            self.p |= 0x01;
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::ClearCarry => {
            self.p &= !0x01;
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::SetDecimal => {
            self.p |= 0x08;
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::ClearDecimal => {
            self.p &= !0x08;
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::SetInterruptDisable => {
            self.p |= 0x04;
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::ClearInterruptDisable => {
            self.p &= !0x04;
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::ClearOverflow => {
            self.p &= !0x40;
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::DecrementX => {
            self.x = self.x.wrapping_sub(1);
            self.update_zero_neg(self.x);
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::DecrementY => {
            self.y = self.y.wrapping_sub(1);
            self.update_zero_neg(self.y);
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::IncrementX => {
            self.x = self.x.wrapping_add(1);
            self.update_zero_neg(self.x);
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::IncrementY => {
            self.x = self.y.wrapping_add(1);
            self.update_zero_neg(self.y);  
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::PushA => {
            bus.write(0x0100 + self.s as u16, self.a);
            //self.mem[(0x0100 + self.s as u16) as usize] = self.a;
            self.s = self.s.wrapping_sub(1);
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::PullA => {
            self.s = self.s.wrapping_add(1);
            self.a = bus.read(0x0100 + self.s as u16);
            //self.a = self.mem[(0x0100 + self.s as u16) as usize];
            self.update_zero_neg(self.a);
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::PushProcessorStatus => {
            bus.write(0x0100 + self.s as u16, self.s | 0x30);
            //self.mem[(0x0100 + self.s as u16) as usize] = self.s | 0x30;
            self.s = self.s.wrapping_sub(1);
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::PullProcessorStatus => {
            // Note that the effect of changing I is delayed one instruction 
            // because the flag is changed after IRQ is polled, delaying the 
            // effect until IRQ is polled in the next instruction like with CLI and SEI. 
            self.s = self.s.wrapping_add(1);
            self.p = bus.read(0x0100 + self.s as u16);
            //self.p = self.mem[(0x0100 + self.s as u16) as usize];
            None
        }
        Instruction::Break => {
            todo!();
            // BRK is often considered a 2-byte instruction with an unused immediate. 
            //self.pc = self.pc.wrapping_add(2);
            /*
            push PC + 2 high byte to stack
            push PC + 2 low byte to stack
            push NV11DIZC flags to stack
            PC = ($FFFE)
            */
            //None
        }
        Instruction::TAX => {
            self.x = self.a;
            self.update_zero_neg(self.x);
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::TAY => {
            self.y = self.a;
            self.update_zero_neg(self.y);
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::TXA => {
            self.a = self.x;
            self.update_zero_neg(self.a);
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::TYA => {
            self.a = self.y;
            self.update_zero_neg(self.a);
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::TSX => {
            self.x = self.s;
            self.update_zero_neg(self.x);
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::TXS => {
            self.s = self.x;
            self.pc = self.pc.wrapping_add(1);
            None
        }
        Instruction::BitTest => {
            // BIT modifies flags, but does not change memory or registers.
            let addr = maybe_operand.expect("Expected Some(AddrMode). Got None.");
            if self.a & bus.read(addr as u16) == 0{
                self.p |= 0x01;
            }
            self.p |= (bus.read(addr as u16) & 0xC0);
            None
        }
        // Instruction::And => {

        // }
        _ => panic!("Invalid Instruction in self.rs:execute()")
        }
    }
}

// fn fetch(cpu: &mut Cpu) -> u8 {
//     self.pc = self.pc.wrapping_add(1);
//     self.mem[self.pc as usize]
// }


mod tests {
    use super::Cpu;
    use crate::memory_bus::MemoryBus;

    fn setup_cpu_with_mem(bytes: &[u8], start: u16) -> (Cpu, MemoryBus) {
        let mut bus = MemoryBus::new();
        for (i, &b) in bytes.iter().enumerate() {
            bus.write(start.wrapping_add(i as u16), b);
        }
        let mut cpu = Cpu::new();
        cpu.pc = start;
        (cpu, bus)
    }

    fn run_instructions(cpu: &mut Cpu, bus: &mut MemoryBus, count: usize) {
        for _ in 0..count {
            cpu.step(bus);
        }
    }

    #[test]
    fn test_fetch_byte_and_word() {
        let (mut cpu, mut bus) = setup_cpu_with_mem(&[0x34, 0x12, 0x78], 0x0200);
        // fetch_byte reads at PC and increments PC
        cpu.pc = 0x0200;    
        assert_eq!(cpu.fetch_byte(&mut bus), 0x34);
        // fetch_word reads low then high (little-endian)
        cpu.pc = 0x0200;
        assert_eq!(cpu.fetch_word(&mut bus), 0x1234);
    }

    #[test]
    fn test_push_pop_stack() {
        let (mut cpu, mut bus) = setup_cpu_with_mem(&[], 0x0200);
        cpu.s = 0xFF;
        cpu.push(&mut bus, 0x42);
        assert_eq!(bus.read(0x01FF), 0x42);
        let v = cpu.pop(&mut bus);
        assert_eq!(v, 0x42);
        assert_eq!(cpu.s, 0xFF);
    }

    #[test]
    fn test_update_zero_neg() {
        let mut cpu = Cpu::new();
        cpu.p = 0;
        cpu.update_zero_neg(0);
        assert_eq!(cpu.p & 0x02, 0x02); // zero set
        cpu.update_zero_neg(0x80);
        assert_eq!(cpu.p & 0x80, 0x80); // negative set
    }

    #[test]
    fn test_nop_executes_and_increments_pc() {
        let (mut cpu, mut bus) = setup_cpu_with_mem(&[0xEA], 0x0200);
        cpu.pc = 0x0200;
        run_instructions(&mut cpu, &mut bus, 1);
        assert_eq!(cpu.pc, 0x0201);
    }

    #[test]
    fn test_tax_sets_x_and_flags() {
        // TAX opcode 0xAA
        let (mut cpu, mut bus) = setup_cpu_with_mem(&[0xAA], 0x8000);
        cpu.pc = 0x8000;
        cpu.a = 0x00;
        run_instructions(&mut cpu, &mut bus, 1);
        assert_eq!(cpu.x, 0x00);
        assert!(cpu.p & 0x02 == 0x02); // zero flag set
        // test negative
        cpu.pc = 0x8000;
        cpu.a = 0x80;
        run_instructions(&mut cpu, &mut bus, 1);
        assert_eq!(cpu.x, 0x80);
        assert!(cpu.p & 0x80 == 0x80); // negative flag set
    }
}