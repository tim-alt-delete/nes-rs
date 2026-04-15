use crate::Kilobytes;
use std::{
    fs::File,
    io::Read
};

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

    /// CPU Memory Map
    /// * Zero Page $0000 - $00FF
    /// * Stack     $0100 - $01FF (with wrapping)
    /// * RAM       $0200 - $07FF (2 KiB)
    /// $0000-$07FF are mirrored three times at $0800-$1FFF. This means that, for example, any
    /// data written to $0000 will also be written to $0800, $1000 and $1800.
    mem: [u8; Kilobytes!(64)],
}

// Interrupts
// The NES has three different types of interrupt, NMI, IRQ and reset.

impl Cpu {
    /// Constructor
    pub fn new() -> Self {
        Cpu {
            a: 0,
            p: 0,
            pc: 0x200, // begin execution at RAM
            s: 0xFF, // start at top of stack
            x: 0,
            y: 0,
            mem: [0; Kilobytes!(64)],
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
        let mut file = File::open(path).expect("Error when opening ROM");
        file.read(&mut self.mem[0x0200..0x07FF])
            .expect("Error when reading ROM");
    }

    fn fetch_byte(&mut self) -> u8 {
        let b = self.bus.read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        b
    }

    fn fetch_word(&mut self) -> u16 {
        let lo = self.fetch_byte() as u16;
        let hi = self.fetch_byte() as u16;
        (hi << 8) | lo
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
    IncrementX,
    IncrementY,
    DecrementX,
    DecrementY,
    PushA,
    PullA,
    PushProcessorStatus,
    PullProcessorStatus,
    ReturnFromInterrupt,
    ReturnFromSubroutine,
    Break,
    TAX, // Transfer A to X
    TAY, // Transfer A to Y
    TXA, // Transfer X to A
    TYA, // Transfer Y to A
    TSX, // Transfer Stack Pointer to X
    TXS, // Transfer X to Stack Pointer

    // Other Opcodes
    BitTest,
    And,
}


fn fetch(cpu: &mut Cpu) -> u8 {
    cpu.pc = cpu.pc.wrapping_add(1);
    cpu.mem[cpu.pc as usize]
}

fn decode(mem: &[u8], pc: usize) -> Result<(Opcode, AddrMode), &'static str> {
    let op = mem[pc];
    match op {
        0xEA => {
            Ok((Opcode::Nop, AddrMode::Implied))
        }
        0x38 => {
            Ok((Opcode::SetCarry, AddrMode::Implied))
        }
        0x18 => {
            Ok((Opcode::ClearCarry, AddrMode::Implied))
        }
        0xF8 => {
            Ok((Opcode::SetDecimal, AddrMode::Implied))
        }
        0xD8 => {
            Ok((Opcode::ClearDecimal, AddrMode::Implied))
        }
        0xB8 => {
            Ok((Opcode::ClearOverflow, AddrMode::Implied))
        }
        0x78 => {
            Ok((Opcode::SetInterruptDisable, AddrMode::Implied))
        }
        0x58 => {
            Ok((Opcode::ClearInterruptDisable, AddrMode::Implied))
        }
        0x48 => {
            Ok((Opcode::PushA, AddrMode::Implied))
        }
        0x08 => {
            Ok((Opcode::PushProcessorStatus, AddrMode::Implied))
        }
        0x68 => {
            Ok((Opcode::PullA, AddrMode::Implied))
        }
        0x28 => {
            Ok((Opcode::PullProcessorStatus, AddrMode::Implied))
        }
        0xE8 => {
            Ok((Opcode::IncrementX, AddrMode::Implied))
        }
        0xCA => {
            Ok((Opcode::DecrementX, AddrMode::Implied))
        }
        0xC8 => {
            Ok((Opcode::IncrementY, AddrMode::Implied))
        }
        0x88 => {
            Ok((Opcode::DecrementY, AddrMode::Implied))
        }
        0x00 => {
            // BRK is often considered a 2-byte instruction with an unused immediate. 
            Ok((Opcode::Break, AddrMode::Implied))
        }
        0xAA => {
            Ok((Opcode::TAX, AddrMode::Implied))
        }
        0xA8 => {
            Ok((Opcode::TAY, AddrMode::Implied))
        }
        0x8A => {
            Ok((Opcode::TXA, AddrMode::Implied))
        }
        0x98 => {
            Ok((Opcode::TYA, AddrMode::Implied))
        }
        0xBA => {
            Ok((Opcode::TSX, AddrMode::Implied))
        }
        0x9A => {
            Ok((Opcode::TXS, AddrMode::Implied))
        }
        0x24 => {
            Ok((Opcode::BitTest, AddrMode::ZeroPage))
        }
        0x2C => {
            Ok((Opcode::BitTest, AddrMode::Absolute))
        }
        // 0x29 => {
        //     Ok((Opcode::And, AddrMode::Immediate))
        // }
        // 0x29 => {
        //     Ok((Opcode::And, AddrMode::Immediate))
        // }
        // 0x29 => {
        //     Ok((Opcode::And, AddrMode::Immediate))
        // }
        // 0x29 => {
        //     Ok((Opcode::And, AddrMode::Immediate))
        // }
        // 0x29 => {
        //     Ok((Opcode::And, AddrMode::Immediate))
        // }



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
        AddrMode::Accumulator => None,
        AddrMode::Immediate => {
            // Peek next memory address for operand
            let v = cpu.mem[cpu.pc.wrapping_add(1) as usize];
            Some(v)
        }
        AddrMode::ZeroPage => {
            let addr = cpu.mem[cpu.pc.wrapping_add(1) as usize] as usize;
            Some(cpu.mem[addr])
        }
        AddrMode::Absolute => {
            let lo = cpu.mem[cpu.pc.wrapping_add(1) as usize] as u16;
            let hi = cpu.mem[cpu.pc.wrapping_add(2) as usize] as u16;
            let addr = (hi << 8) | lo;
            Some(cpu.mem[addr as usize])
        }
        _ => panic!("Invalid Address Mode in cpu.rs:execute()"),
    };

    match opcode {
        // Implied Opcodes
        // set: p |= 0xNM
        // clear: p &= !0xNM
        Opcode::Nop => {
            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::SetCarry => {
            cpu.p |= 0x01;
            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::ClearCarry => {
            cpu.p &= !0x01;
            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::SetDecimal => {
            cpu.p |= 0x08;
            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::ClearDecimal => {
            cpu.p &= !0x08;
            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::SetInterruptDisable => {
            cpu.p |= 0x04;
            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::ClearInterruptDisable => {
            cpu.p &= !0x04;
            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::ClearOverflow => {
            cpu.p &= !0x40;
            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::DecrementX => {
            cpu.x = cpu.x.wrapping_sub(1);
            // Result is Zero
            if cpu.x == 0 {
                cpu.p |= 0x02;
            } else {
                cpu.p &= !0x02;
            }
            // Result is Negative
            if cpu.x & 0x80 != 0 {
                cpu.p |= 0x80
            } else {
                cpu.p &= !0x80
            }

            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::DecrementY => {
            cpu.y = cpu.y.wrapping_sub(1);
            // Result is Zero
            if cpu.y == 0 {
                cpu.p |= 0x02;
            } else {
                cpu.p &= !0x02;
            }
            // Result is Negative
            if cpu.y & 0x80 != 0 {
                cpu.p |= 0x80
            } else {
                cpu.p &= !0x80
            }

            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::IncrementX => {
            cpu.x = cpu.x.wrapping_add(1);

            if cpu.x == 0 {
                cpu.p |= 0x02;
            } else {
                cpu.p &= !0x02;
            }
            // Result is Negative
            if cpu.x & 0x80 != 0 {
                cpu.p |= 0x80
            } else {
                cpu.p &= !0x80
            }

            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::IncrementY => {
            cpu.x = cpu.y.wrapping_add(1);
            // Result is Zero
            if cpu.y == 0 {
                cpu.p |= 0x02;
            } else {
                cpu.p &= !0x02;
            }
            // Result is Negative
            if cpu.y & 0x80 != 0 {
                cpu.p |= 0x80
            } else {
                cpu.p &= !0x80
            }
            
            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::PushA => {
            cpu.mem[(0x0100 + cpu.s as u16) as usize] = cpu.a;
            cpu.s = cpu.s.wrapping_sub(1);
            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::PullA => {
            cpu.s = cpu.s.wrapping_add(1);
            cpu.a = cpu.mem[(0x0100 + cpu.s as u16) as usize];

            // Result is Zero
            if cpu.a == 0 {
                cpu.p |= 0x02;
            } else {
                cpu.p &= !0x02;
            }
            // Result is Negative
            if cpu.a & 0x80 != 0 {
                cpu.p |= 0x80
            } else {
                cpu.p &= !0x80
            }

            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::PushProcessorStatus => {
            cpu.mem[(0x0100 + cpu.s as u16) as usize] = cpu.s | 0x30;
            cpu.s = cpu.s.wrapping_sub(1);
            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::PullProcessorStatus => {
            // Note that the effect of changing I is delayed one instruction 
            // because the flag is changed after IRQ is polled, delaying the 
            // effect until IRQ is polled in the next instruction like with CLI and SEI. 
            cpu.s = cpu.s.wrapping_add(1);
            cpu.p = cpu.mem[(0x0100 + cpu.s as u16) as usize];
            
            None
        }
        Opcode::Break => {
            todo!();
            // BRK is often considered a 2-byte instruction with an unused immediate. 
            //cpu.pc = cpu.pc.wrapping_add(2);
            /*
            push PC + 2 high byte to stack
            push PC + 2 low byte to stack
            push NV11DIZC flags to stack
            PC = ($FFFE)
            */
            //None
        }
        Opcode::TAX => {
            cpu.x = cpu.a;
            // Result is Zero
            if cpu.a == 0 {
                cpu.p |= 0x02;
            } else {
                cpu.p &= !0x02;
            }
            // Result is Negative
            if cpu.a & 0x80 != 0 {
                cpu.p |= 0x80
            } else {
                cpu.p &= !0x80
            }

            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::TAY => {
            cpu.y = cpu.a;
            // Result is Zero
            if cpu.a == 0 {
                cpu.p |= 0x02;
            } else {
                cpu.p &= !0x02;
            }
            // Result is Negative
            if cpu.a & 0x80 != 0 {
                cpu.p |= 0x80
            } else {
                cpu.p &= !0x80
            }

            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::TXA => {
            cpu.a = cpu.x;
            // Result is Zero
            if cpu.a == 0 {
                cpu.p |= 0x02;
            } else {
                cpu.p &= !0x02;
            }
            // Result is Negative
            if cpu.a & 0x80 != 0 {
                cpu.p |= 0x80
            } else {
                cpu.p &= !0x80
            }

            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::TYA => {
            cpu.a = cpu.y;
            // Result is Zero
            if cpu.a == 0 {
                cpu.p |= 0x02;
            } else {
                cpu.p &= !0x02;
            }
            // Result is Negative
            if cpu.a & 0x80 != 0 {
                cpu.p |= 0x80
            } else {
                cpu.p &= !0x80
            }

            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::TSX => {
            cpu.x = cpu.s;
            // Result is Zero
            if cpu.x == 0 {
                cpu.p |= 0x2;
            } else {
                cpu.p &= !0x02;
            }
            // Result is Negative
            if cpu.x & 0x80 != 0 {
                cpu.p |= 0x80
            } else {
                cpu.p &= !0x80
            }

            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::TXS => {
            cpu.s = cpu.x;
            cpu.pc = cpu.pc.wrapping_add(1);
            None
        }
        Opcode::BitTest => {
            // BIT modifies flags, but does not change memory or registers.
            let addr = maybe_operand.expect("Expected Some(AddrMode). Got None.");
            if cpu.a & cpu.mem[addr as usize] == 0{
                cpu.p |= 0x01;
            }
            cpu.p |= (cpu.mem[addr as usize] & 0xC0);
            None
        }
        Opcode::And => {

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