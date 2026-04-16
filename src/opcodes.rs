pub enum AddrMode {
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
    IndirectX,
    IndirectY,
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

pub enum Instruction {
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

    // Other Instructions
    AddWithCarry,
    SubtractWithCarry,
    And,
    ArithmeticShiftLeft,
    BitTest,
    BranchInstruction,
    CompareAccumulator,
    CompareX,
    CompareY,
    DecrementMemory,
    ExclusiveOr,
    FlagInstructions,
    IncrementMemory,
    Jump,
    JumpToSubroutine,
    LoadAccumulator,
    LoadX,
    LoadY,
    LogicalShiftRight,
    OrA, // Bitwise OR with Accumulator
    RotateLeft,
    RotateRight,
    ShiftRight,
    StoreAccumulator,
    StoreX,
    StoreY,

    BranchOnPlus,
    BranchOnMinus,      
    BranchOnOverflowClear,
    BranchOnOverflowSet,
    BranchOnCarrySet,
    BranchOnCarryClear,
    BranchOnEqual,
    BranchOnNotEqual,
}

pub fn decode(opcode: u8) -> Result<(Instruction, AddrMode), &'static str> {
    match opcode {
        0xEA => {
            Ok((Instruction::Nop, AddrMode::Implied))
        }
        0x38 => {
            Ok((Instruction::SetCarry, AddrMode::Implied))
        }
        0x18 => {
            Ok((Instruction::ClearCarry, AddrMode::Implied))
        }
        0xF8 => {
            Ok((Instruction::SetDecimal, AddrMode::Implied))
        }
        0xD8 => {
            Ok((Instruction::ClearDecimal, AddrMode::Implied))
        }
        0xB8 => {
            Ok((Instruction::ClearOverflow, AddrMode::Implied))
        }
        0x78 => {
            Ok((Instruction::SetInterruptDisable, AddrMode::Implied))
        }
        0x58 => {
            Ok((Instruction::ClearInterruptDisable, AddrMode::Implied))
        }
        0x48 => {
            Ok((Instruction::PushA, AddrMode::Implied))
        }
        0x08 => {
            Ok((Instruction::PushProcessorStatus, AddrMode::Implied))
        }
        0x68 => {
            Ok((Instruction::PullA, AddrMode::Implied))
        }
        0x28 => {
            Ok((Instruction::PullProcessorStatus, AddrMode::Implied))
        }
        0xE8 => {
            Ok((Instruction::IncrementX, AddrMode::Implied))
        }
        0xCA => {
            Ok((Instruction::DecrementX, AddrMode::Implied))
        }
        0xC8 => {
            Ok((Instruction::IncrementY, AddrMode::Implied))
        }
        0x88 => {
            Ok((Instruction::DecrementY, AddrMode::Implied))
        }
        0x00 => {
            // BRK is often considered a 2-byte instruction with an unused immediate. 
            Ok((Instruction::Break, AddrMode::Implied))
        }
        0xAA => {
            Ok((Instruction::TAX, AddrMode::Implied))
        }
        0xA8 => {
            Ok((Instruction::TAY, AddrMode::Implied))
        }
        0x8A => {
            Ok((Instruction::TXA, AddrMode::Implied))
        }
        0x98 => {
            Ok((Instruction::TYA, AddrMode::Implied))
        }
        0xBA => {
            Ok((Instruction::TSX, AddrMode::Implied))
        }
        0x9A => {
            Ok((Instruction::TXS, AddrMode::Implied))
        }
        0x24 => {
            Ok((Instruction::BitTest, AddrMode::ZeroPage))
        }
        0x2C => {
            Ok((Instruction::BitTest, AddrMode::Absolute))
        }
        0x69 => {
            Ok((Instruction::AddWithCarry, AddrMode::Immediate))
        }
        0x65 => {
            Ok((Instruction::AddWithCarry, AddrMode::ZeroPage))
        }
        0x75 => {
            Ok((Instruction::AddWithCarry, AddrMode::ZeroPageX))
        }
        0x6D => {
            Ok((Instruction::AddWithCarry, AddrMode::Absolute))
        }
        0x7D => {
            Ok((Instruction::AddWithCarry, AddrMode::AbsoluteX))
        }
        0x79 => {
            Ok((Instruction::AddWithCarry, AddrMode::AbsoluteY))
        }
        0x61 => {
            Ok((Instruction::AddWithCarry, AddrMode::IndirectX))
        }
        0x71 => {
            Ok((Instruction::AddWithCarry, AddrMode::IndirectY))
        }
        0x29 => {
            Ok((Instruction::And, AddrMode::Immediate))
        }
        0x25 => {
            Ok((Instruction::And, AddrMode::ZeroPage))
        }
        0x35 => {
            Ok((Instruction::And, AddrMode::ZeroPageX))
        }
        0x2D => {
            Ok((Instruction::And, AddrMode::Absolute))
        }
        0x3D => {
            Ok((Instruction::And, AddrMode::AbsoluteX))
        }
        0x39 => {
            Ok((Instruction::And, AddrMode::AbsoluteY))
        }
        0x21 => {
            Ok((Instruction::And, AddrMode::IndirectX))
        }
        0x31 => {
            Ok((Instruction::And, AddrMode::IndirectY))
        }
        0x0A => {
            Ok((Instruction::ArithmeticShiftLeft, AddrMode::Accumulator))
        }
        0x06 => {
            Ok((Instruction::ArithmeticShiftLeft, AddrMode::ZeroPage))
        }
        0x16 => {
            Ok((Instruction::ArithmeticShiftLeft, AddrMode::ZeroPageX))
        }
        0x0E => {
            Ok((Instruction::ArithmeticShiftLeft, AddrMode::Absolute))
        }
        0x1E => {
            Ok((Instruction::ArithmeticShiftLeft, AddrMode::AbsoluteX))
        }
        0x24 => {
            Ok((Instruction::BitTest, AddrMode::ZeroPage))
        }
        0x2C => {
            Ok((Instruction::BitTest, AddrMode::Absolute))
        }
        0x10 => {
            Ok((Instruction::BranchOnPlus, AddrMode::Relative))
        }
        0x30 => {
            Ok((Instruction::BranchOnMinus, AddrMode::Relative))
        }
        0x50 => {
            Ok((Instruction::BranchOnOverflowClear, AddrMode::Relative))
        }
        0x70 => {
            Ok((Instruction::BranchOnOverflowSet, AddrMode::Relative))
        }
        0x90 => {
            Ok((Instruction::BranchOnCarryClear, AddrMode::Relative))
        }
        0xB0 => {
            Ok((Instruction::BranchOnCarrySet, AddrMode::Relative))
        }
        0xD0 => {
            Ok((Instruction::BranchOnNotEqual, AddrMode::Relative))
        }
        0xF0 => {
            Ok((Instruction::BranchOnEqual, AddrMode::Relative))
        }
        0xC9 => {
            Ok((Instruction::CompareAccumulator, AddrMode::Immediate))
        }
        0xC5 => {
            Ok((Instruction::CompareAccumulator, AddrMode::ZeroPage))
        }
        0xD5 => {
            Ok((Instruction::CompareAccumulator, AddrMode::ZeroPageX))
        }
        0xCD => {
            Ok((Instruction::CompareAccumulator, AddrMode::Absolute))
        }
        0xDD => {
            Ok((Instruction::CompareAccumulator, AddrMode::AbsoluteX))
        }
        0xD9 => {
            Ok((Instruction::CompareAccumulator, AddrMode::AbsoluteY))
        }
        0xC1 => {
            Ok((Instruction::CompareAccumulator, AddrMode::IndirectX))
        }
        0xD1 => {
            Ok((Instruction::CompareAccumulator, AddrMode::IndirectY))
        }
        0xE0 => {
            Ok((Instruction::CompareX, AddrMode::Immediate))
        }
        0xE4 => {
            Ok((Instruction::CompareX, AddrMode::ZeroPage))
        }
        0xEC => {
            Ok((Instruction::CompareX, AddrMode::Absolute))
        }
        0xC0 => {
            Ok((Instruction::CompareY, AddrMode::Immediate))
        }
        0xC4 => {
            Ok((Instruction::CompareY, AddrMode::ZeroPage))
        }
        0xCC => {
            Ok((Instruction::CompareY, AddrMode::Absolute))
        }
        0xC6 => {
            Ok((Instruction::DecrementMemory, AddrMode::ZeroPage))
        }
        0xD6 => {
            Ok((Instruction::DecrementMemory, AddrMode::ZeroPageX))
        }
        0xCE => {
            Ok((Instruction::DecrementMemory, AddrMode::Absolute))
        }
        0xDE => {
            Ok((Instruction::DecrementMemory, AddrMode::AbsoluteX))
        }
        0x49 => {
            Ok((Instruction::ExclusiveOr, AddrMode::Immediate))
        }
        0x45 => {
            Ok((Instruction::ExclusiveOr, AddrMode::ZeroPage))
        }
        0x55 => {
            Ok((Instruction::ExclusiveOr, AddrMode::ZeroPageX))
        }
        0x4D => {
            Ok((Instruction::ExclusiveOr, AddrMode::Absolute))
        }
        0x5D => {
            Ok((Instruction::ExclusiveOr, AddrMode::AbsoluteX))
        }
        0x59 => {
            Ok((Instruction::ExclusiveOr, AddrMode::AbsoluteY))
        }
        0x41 => {
            Ok((Instruction::ExclusiveOr, AddrMode::IndirectX))
        }
        0x51 => {
            Ok((Instruction::ExclusiveOr, AddrMode::IndirectY))
        }
        0xE6 => {
            Ok((Instruction::IncrementMemory, AddrMode::ZeroPage))
        }
        0xF6 => {
            Ok((Instruction::IncrementMemory, AddrMode::ZeroPageX))
        }
        0xEE => {
            Ok((Instruction::IncrementMemory, AddrMode::Absolute))
        }
        0xFE => {
            Ok((Instruction::IncrementMemory, AddrMode::AbsoluteX))
        }
        0x4C => {
            Ok((Instruction::Jump, AddrMode::Absolute))
        }
        0x6C => {
            /*
            AN INDIRECT JUMP MUST NEVER USE A VECTOR BEGINNING ON THE LAST BYTE OF A PAGE

            For example if address $3000 contains $40, $30FF contains $80, and $3100 contains $50, 
            the result of JMP ($30FF) will be a transfer of control to $4080 rather than $5080 as 
            you intended i.e. the 6502 took the low byte of the address from $30FF and the high byte from $3000. 
            */
            Ok((Instruction::Jump, AddrMode::Indirect))
        }
        0x20 => {
            Ok((Instruction::JumpToSubroutine, AddrMode::Absolute))
        }
        0xA9 => {
                Ok((Instruction::LoadAccumulator, AddrMode::Immediate))
        }
        0xA5 => {
                Ok((Instruction::LoadAccumulator, AddrMode::ZeroPage))
        }
        0xB5 => {
                Ok((Instruction::LoadAccumulator, AddrMode::ZeroPageX))
        }
        0xAD => {
                Ok((Instruction::LoadAccumulator, AddrMode::Absolute))
        }
        0xBD => {
                Ok((Instruction::LoadAccumulator, AddrMode::AbsoluteX))
        }
        0xB9 => {
                Ok((Instruction::LoadAccumulator, AddrMode::AbsoluteY))
        }
        0xA1 => {
                Ok((Instruction::LoadAccumulator, AddrMode::IndirectX))
        }
        0xB1 => {
                Ok((Instruction::LoadAccumulator, AddrMode::IndirectY))
        }
        0xA2 => {
                Ok((Instruction::LoadX, AddrMode::Immediate))
        }
        0xA6 => {
                Ok((Instruction::LoadX, AddrMode::ZeroPage))
        }
        0xB6 => {
                Ok((Instruction::LoadX, AddrMode::ZeroPageY))
        }
        0xAE => {
                Ok((Instruction::LoadX, AddrMode::Absolute))
        }
        0xBE => {
                Ok((Instruction::LoadX, AddrMode::AbsoluteY))
        }
        0xA0 => {
                Ok((Instruction::LoadY, AddrMode::Immediate))
        }
        0xA4 => {
                Ok((Instruction::LoadY, AddrMode::ZeroPage))
        }
        0xB4 => {
                Ok((Instruction::LoadY, AddrMode::ZeroPageX))
        }
        0xAC => {
                Ok((Instruction::LoadY, AddrMode::Absolute))
        }
        0xBC => {
                Ok((Instruction::LoadY, AddrMode::AbsoluteX))
        }

        0x4A => {
            Ok((Instruction::LogicalShiftRight, AddrMode::Accumulator))
        }
        0x46 => {
            Ok((Instruction::LogicalShiftRight, AddrMode::ZeroPage))
        }
        0x56 => {
            Ok((Instruction::LogicalShiftRight, AddrMode::ZeroPageX))
        }
        0x4E => {
            Ok((Instruction::LogicalShiftRight, AddrMode::Absolute))
        }
        0x5E => {
            Ok((Instruction::LogicalShiftRight, AddrMode::AbsoluteX))
        }
        0x09 => {
                Ok((Instruction::OrA, AddrMode::Immediate))
        }
        0x05 => {
                Ok((Instruction::OrA, AddrMode::ZeroPage))
        }
        0x15 => {
                Ok((Instruction::OrA, AddrMode::ZeroPageX))
        }
        0x0D => {
                Ok((Instruction::OrA, AddrMode::Absolute))
        }
        0x1D => {
                Ok((Instruction::OrA, AddrMode::AbsoluteX))
        }
        0x19 => {
                Ok((Instruction::OrA, AddrMode::AbsoluteY))
        }
        0x01 => {
                Ok((Instruction::OrA, AddrMode::IndirectX))
        }
        0x11 => {
                Ok((Instruction::OrA, AddrMode::IndirectY))
        }
        0x2A => {
                Ok((Instruction::RotateLeft, AddrMode::Accumulator))
        }
        0x26 => {
                Ok((Instruction::RotateLeft, AddrMode::ZeroPage))
        }
        0x36 => {
                Ok((Instruction::RotateLeft, AddrMode::ZeroPageX))
        }
        0x2E => {
                Ok((Instruction::RotateLeft, AddrMode::Absolute))
        }
        0x3E => {
                Ok((Instruction::RotateLeft, AddrMode::AbsoluteX))
        }
        0x6A => {
                Ok((Instruction::RotateRight, AddrMode::Accumulator))
        }
        0x66 => {
                Ok((Instruction::RotateRight, AddrMode::ZeroPage))
        }
        0x76 => {
                Ok((Instruction::RotateRight, AddrMode::ZeroPageX))
        }
        0x6E => {
                Ok((Instruction::RotateRight, AddrMode::Absolute))
        }
        0x7E => {
                Ok((Instruction::RotateRight, AddrMode::AbsoluteX))
        }
        0xE9 => {
                Ok((Instruction::SubtractWithCarry, AddrMode::Immediate))
        }
        0xE5 => {
                Ok((Instruction::SubtractWithCarry, AddrMode::ZeroPage))
        }
        0xF5 => {
                Ok((Instruction::SubtractWithCarry, AddrMode::ZeroPageX))
        }
        0xED => {
                Ok((Instruction::SubtractWithCarry, AddrMode::Absolute))
        }
        0xFD => {
                Ok((Instruction::SubtractWithCarry, AddrMode::AbsoluteX))
        }
        0xF9 => {
                Ok((Instruction::SubtractWithCarry, AddrMode::AbsoluteY))
        }
        0xE1 => {
                Ok((Instruction::SubtractWithCarry, AddrMode::IndirectX))
        }
        0xF1 => {
                Ok((Instruction::SubtractWithCarry, AddrMode::IndirectY))
        }
        0x85 => {
                Ok((Instruction::StoreAccumulator, AddrMode::ZeroPage))
        }
        0x95 => {
                Ok((Instruction::StoreAccumulator, AddrMode::ZeroPageX))
        }
        0x8D => {
                Ok((Instruction::StoreAccumulator, AddrMode::Absolute))
        }
        0x9D => {
                Ok((Instruction::StoreAccumulator, AddrMode::AbsoluteX))
        }
        0x99 => {
                Ok((Instruction::StoreAccumulator, AddrMode::AbsoluteY))
        }
        0x81 => {
                Ok((Instruction::StoreAccumulator, AddrMode::IndirectX))
        }
        0x91 => {
                Ok((Instruction::StoreAccumulator, AddrMode::IndirectY))
        }
        0x86 => {
                Ok((Instruction::StoreX, AddrMode::ZeroPage))
        }
        0x96 => {
                Ok((Instruction::StoreX, AddrMode::ZeroPageY))
        }
        0x8E => {
                Ok((Instruction::StoreX, AddrMode::Absolute))
        }
        0x84 => {
                Ok((Instruction::StoreY, AddrMode::ZeroPage))
        }
        0x94 => {
                Ok((Instruction::StoreY, AddrMode::ZeroPageX))
        }
        0x8C => {
                Ok((Instruction::StoreY, AddrMode::Absolute))
        }
        _ => Err("invalid opcode"),
    }
}