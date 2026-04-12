use crate::Kilobytes;
use std::{
    fs::File,
    io::Read
};

/// The 6502 is a little endian processor which means that addresses are stored in memory 
/// least significant byte first, for example the address $1234 would be stored in memory as
/// $34 at memory location x and $12 at memory location (x + 1).
pub struct Cpu {
    /// # Registers
    /// Accumulator
    a: u8,
    /// 7-bit Process Status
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
    s: u8,
    /// Index X
    /// X can get/set the stack pointer
    x: u8,
    /// Index y
    y: u8,

    /// CPU Memory Map
    /// * Zero Page $0000 - $00FF
    /// * Stack     $0100 - $01FF
    /// * RAM       $0200 - $07FF (2 KiB)
    memory: [u8; Kilobytes!(64)],
    // The stack address space is hardwired to memory page $01, 
    // i.e. the address range $0100–$01FF (256–511). If
}

// Init: SP = 0xFF
// push(value): addr = 0x0100u16 | (SP as u16); mem[addr] = value; SP = SP.wrapping_sub(1);
// pop() -> value:  SP = SP.wrapping_add(1); addr = 0x0100u16 | (SP as u16); value = mem[addr];

// Interrupts
// The NES has three different types of interrupt, NMI, IRQ and reset.

impl Cpu {
    pub fn new() -> Self {
        Cpu {
            a: 0,
            p: 0,
            pc: 0,
            s: 0xFF,
            x: 0,
            y: 0,
            memory: [0; Kilobytes!(64)],
        }
    }

    pub fn initialize(&mut self) {
        self._load_rom();
    }

    fn _load_rom(&mut self) {
        let mut args = std::env::args();
        args.next();
        let rom_path = args.next();

        match rom_path {
            Some(path) => self._load_rom_from_path(&path),
            None => panic!("Could not load ROM file"), //(),
        }
    }

    fn _load_rom_from_path(&mut self, path: &str) {
        let mut file = File::open(path).expect("Erro when open ROM");
        file.read(&mut self.memory[0x0200..0x07FF])
            .expect("Erro when read");
        self.pc = 0x200;
    }
}

enum AddrMode {
    /// Convention:
    /// * $(0x12) -> Address Location 0x12
    /// * #(0x12) -> Literal 0x12: u8
    /// * &(0x12) -> Dereference, value located at $(0x12)
    ///
    /*
    Memory locations
    $0000-$07FF are mirrored three times at $0800-$1FFF. This means that, for example, any
    data written to $0000 will also be written to $0800, $1000 and $1800.
     */
    ZeroPage(u8),       // $(0xaa) -> $(0x00aa)
    // Indexed Zero Index
    ZeroPageX(u8),      // $(0xaa), X -> $(0x00aa + X)
    ZeroPageY(u8),      // $(0xaa), Y -> $(0x00aa + Y) This mode can only be used with LDX (Load X Register) and STX (Store X Register)
    Absolute(u16),      // (0xaa), (0xbb) -> (0xbbaa)
    // Indexed Absolute
    AbsoluteX(u16),     // $(0xaaaa), X -> $(0xaaaa + X)
    AbsoluteY(u16),     // $(0xaaaa), Y -> $(0xaaaa + Y)
    Indirect(u16),      // $(0xbbcc) -> &(0xccbb) CAT &(0xccbb + 1)
    Implied(),
    // Some instructions operate directly on the contents of the accumulator. The only instructions
    // to use this addressing mode are the shift instructions, ASL (Arithmetic Shift Left), LSR
    // (Logical Shift Right), ROL (Rotate Left) and ROR (Rotate Right).          
    Accumulator(),
    Immediate(u8),      // AND #0x12
    Relative(i8),       // Conditionally move the Program Counter (forward (+) or backward (-))
    PreIndexed(u8),     // &(PC)
    PostIndexed(),
}

// fn fetch(cpu: Cpu) -> u16 {

// }

fn decode(mem: &[u8], pc: usize) -> Result<((Opcode, AddrMode), usize), &'static str> {
    let op = mem[pc];
    match op {
        0x69 => {
            let imm = mem[pc + 1];
            Ok(((Opcode::AddCarry(imm), AddrMode::Immediate(imm)), pc + 2))
        }
        _ => Err("invalid opcode"),
    }
}


enum Opcode {
    AddCarry(u8) //
}

// let (op, mode) = decode(&mut cpu);
// match op {
//     Opcode::ADC => {
//         let val = fetch_operand(&cpu, mode);
//         adc(&mut cpu, val);
//     }
//     Opcode::LDA => { /* ... */ }
//     // ...
// }


mod tests {
    use super::Cpu;
    use crate::Kilobytes;
    #[test]
    fn new_cpu() {
        let cpu = Cpu::new();
        assert!(cpu.a == 0);
    }
}