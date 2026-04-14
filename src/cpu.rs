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
    /// * Stack     $0100 - $01FF (with wrapping)
    /// * RAM       $0200 - $07FF (2 KiB)
    memory: [u8; Kilobytes!(64)],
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
        let mut file = File::open(path).expect("Error when open ROM");
        file.read(&mut self.memory[0x0200..0x07FF])
            .expect("Error when read");
        self.pc = 0x200;
    }
}

enum AddrMode {
    /// Convention:
    /// * $(0x12) -> Address Location 0x12
    /// * #(0x12) -> Literal u8 0x12
    /// * &(0x12) -> Dereference, value located at $(0x12)
    ///
    /*
    Memory locations
    $0000-$07FF are mirrored three times at $0800-$1FFF. This means that, for example, any
    data written to $0000 will also be written to $0800, $1000 and $1800.
     */
    ZeroPage,       // $(0xaa) -> $(0x00aa)
    // Indexed Zero Index
    ZeroPageX,      // $(0xaa), X -> $(0x00aa + X)
    ZeroPageY,      // $(0xaa), Y -> $(0x00aa + Y) This mode can only be used with LDX (Load X Register) and STX (Store X Register)
    Absolute,      // (0xaa), (0xbb) -> (0xbbaa)
    // Indexed Absolute
    AbsoluteX,     // $(0xaaaa), X -> $(0xaaaa + X)
    AbsoluteY,     // $(0xaaaa), Y -> $(0xaaaa + Y)
    Indirect,      // $(0xbbcc) -> &(0xccbb) CAT &(0xccbb + 1)
    Implied,
    // Some instructions operate directly on the contents of the accumulator. The only instructions
    // to use this addressing mode are the shift instructions, ASL (Arithmetic Shift Left), LSR
    // (Logical Shift Right), ROL (Rotate Left) and ROR (Rotate Right).          
    Accumulator,
    Immediate,      // AND #0x12
    Relative,       // Conditionally move the Program Counter (forward (+) or backward (-))
    PreIndexed,     // &(PC)
    PostIndexed,
}

enum Opcode {
    /// Implied Operations
    Nop, // No-Operation
    SetCarry,
    SetDecimal,
    SetInterruptDisable,
    ClearCarry,
    ClearDecimal,
    ClearInterruptDisable,
    ClearOverflow,
    DecrementX,
    DecrementY,
    PushA,
    PullA,
    PullProcessorStatus,
    ReturnFromInterrupt,
    ReturnFromSubroutine,
}


fn fetch(cpu: &mut Cpu) -> u16 {
    cpu.pc += 1
    cpu.memory[cpu.pc as usize]
}

fn decode(mem: &[u8], pc: usize) -> Result<((Opcode, AddrMode), usize), &'static str> {
    let op = mem[pc];
    match op {
        0xEA => {
            Ok(((Opcode::Nop, AddrMode::Implied), 1))
        }
        // 0x69 => {
        //     let imm = mem[pc + 1];
        //     Ok(((Opcode::AddCarry(imm), AddrMode::Immediate(imm)), pc + 2))
        // },
        _ => Err("invalid opcode"),
    }
}

fn execute(cpu: &mut Cpu, opcode: Opcode, addr_mode: AddrMode) -> Option<(u16)> {
    // if an instruction needs an operand, read it here based on addr_mode
    let maybe_operand: Option<u8> = match addr_mode {
        AddrMode::Implied => None,
        AddrMode::Immediate => {
            let v = cpu.memory[cpu.pc.wrapping_add(1) as usize];
            Some(v)
        }
        AddrMode::ZeroPage => {
            let addr = cpu.memory[cpu.pc.wrapping_add(1) as usize] as usize;
            Some(cpu.memory[addr])
        }
        AddrMode::Absolute => {
            let lo = cpu.memory[cpu.pc.wrapping_add(1) as usize] as u16;
            let hi = cpu.memory[cpu.pc.wrapping_add(2) as usize] as u16;
            let addr = (hi << 8) | lo;
            Some(cpu.memory[addr as usize])
        }
        // handle other modes...
        _ => panic!("Invalid Address Mode in cpu.rs:execute()"),
    };

    match opcode {
        // Implied Opcodes
        Opcode::Nop => {
            cpu.pc += 1;
            None
        }
        Opcode::SetCarry => {
            cpu.p |= 0x01;
            cpu.pc += 1;
            None
        }
        Opcode::ClearCarry => {
            cpu.p &= 0xFE;
            cpu.pc += 1;
            None
        }
        Opcode::SetDecimal => {
            cpu.p |= 0x08;
            cpu.pc += 1;
            None
        }
        Opcode::ClearDecimal => {
            cpu.p &= 0xF7;
            cpu.pc += 1;
            None
        }
        Opcode::SetInterruptDisable => {
            cpu.p |= 0x04;
            cpu.pc += 1;
            None
        }
        Opcode::ClearInterruptDisable => {
            cpu.p &= 0xFB;
            cpu.pc += 1;
            None
        }
        Opcode::ClearOverflow => {
            cpu.p &= 0xBF;
            cpu.pc += 1;
            None
        }
        Opcode::DecrementX => {
            // TODO: Verify this code
            cpu.x = cpu.x.wrapping_sub(1);
            if cpu.x == 0 {
                cpu.p |= 0x02;
            } else {
                cpu.p &= !0x02;
            }

            if cpu.x == 0xFF {
                cpu.p |= 0x08
            } else {
                cpu.x &= !0x80
            }

            None
        }
        _ => panic!("Invalid Opcode in cpu.rs:execute()")
    }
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