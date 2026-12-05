//! Created by Zachary Lebak
//!
//! Defines every instruction that is supported by this emulator,
//! as well as a way to convert an opcode from u16 to an instruction.
//!
//!

// Instr
/// All of the different instruction types,
/// (according to https://tobiasvl.github.io/blog/write-a-chip-8-emulator/#instructions))
#[derive(Debug, Clone, Copy, PartialEq)] // easily compare, copy, and print instructions
pub enum Instr {
    ClearScreen,                     // 00E0
    Jump { nnn: u16 },               // 1NNN
    Return,                          // 00EE
    Call { nnn: u16 },               // 2NNN
    Equals { x: u8, nn: u8 },        // 3XNN
    NotEquals { x: u8, nn: u8 },     // 4XNN
    EqualsReg { x: u8, y: u8 },      // 5XY0
    NotEqualsReg { x: u8, y: u8 },   // 9XY0
    Set { x: u8, nn: u8 },           // 6XNN
    Add { x: u8, nn: u8 },           // 7XNN
    SetReg { x: u8, y: u8 },         // 8XY0
    BinOrReg { x: u8, y: u8 },       // 8XY1
    BinAndReg { x: u8, y: u8 },      // 8XY2
    LogXorReg { x: u8, y: u8 },      // 8XY3
    AddReg { x: u8, y: u8 },         // 8XY4
    XSubYReg { x: u8, y: u8 },       // 8XY5
    YSubXReg { x: u8, y: u8 },       // 8XY7
    RightShift { x: u8, y: u8 },     // 8XY6
    LeftShift { x: u8, y: u8 },      // 8XYE
    SetIndex { nnn: u16 },           // ANNN
    JumpOffset { nnn: u16, x: u8 },  // BNNN / BXNN
    Random { x: u8, nn: u8 },        // CXNN
    Display { x: u8, y: u8, n: u8 }, // DXYN
    SkipPressed { x: u8 },           // EX9E
    SkipNotPressed { x: u8 },        // EXA1
    GetDelayTimer { x: u8 },         // FX07
    SetDelayTimer { x: u8 },         // FX15
    SetSoundTimer { x: u8 },         // FX18
    AddIndex { x: u8 },              // FX1E
    GetKey { x: u8 },                // FX0A
    FontChar { x: u8 },              // FX29
    Bcd { x: u8 },                   // FX33
    RegToMemory { x: u8 },           // FX55
    MemoryToReg { x: u8 },           // FX65
    Unknown(u16),
}

// Impl From
/// Used to convert u16 opcode to instruction
impl From<u16> for Instr {
    fn from(op: u16) -> Self {
        use Instr::*;

        // pull each piece out of opcode
        let a = op >> 12;
        let x = ((op >> 8) & 0xF) as u8;
        let y = ((op >> 4) & 0xF) as u8;
        let n = (op & 0xF) as u8;
        let nn = (op & 0xFF) as u8;
        let nnn = op & 0xFFF;

        // match instruction code
        match (a, x, y, n) {
            (0x0, 0x0, 0xE, 0x0) => ClearScreen,
            (0x0, 0x0, 0xE, 0xE) => Return,
            (0xE, _, 0x9, 0xE) => SkipPressed { x },
            (0xE, _, 0xA, 0x1) => SkipNotPressed { x },
            (0xF, _, 0x0, 0x7) => GetDelayTimer { x },
            (0xF, _, 0x1, 0x5) => SetDelayTimer { x },
            (0xF, _, 0x1, 0x8) => SetSoundTimer { x },
            (0xF, _, 0x1, 0xE) => AddIndex { x },
            (0xF, _, 0x0, 0xA) => GetKey { x },
            (0xF, _, 0x2, 0x9) => FontChar { x },
            (0xF, _, 0x3, 0x3) => Bcd { x },
            (0xF, _, 0x5, 0x5) => RegToMemory { x },
            (0xF, _, 0x6, 0x5) => MemoryToReg { x },
            (0x5, _, _, 0x0) => EqualsReg { x, y },
            (0x9, _, _, 0x0) => NotEqualsReg { x, y },
            (0x8, _, _, 0x0) => SetReg { x, y },
            (0x8, _, _, 0x1) => BinOrReg { x, y },
            (0x8, _, _, 0x2) => BinAndReg { x, y },
            (0x8, _, _, 0x3) => LogXorReg { x, y },
            (0x8, _, _, 0x4) => AddReg { x, y },
            (0x8, _, _, 0x5) => XSubYReg { x, y },
            (0x8, _, _, 0x7) => YSubXReg { x, y },
            (0x8, _, _, 0x6) => RightShift { x, y },
            (0x8, _, _, 0xE) => LeftShift { x, y },
            (0x1, _, _, _) => Jump { nnn },
            (0x2, _, _, _) => Call { nnn },
            (0x3, _, _, _) => Equals { x, nn },
            (0x4, _, _, _) => NotEquals { x, nn },
            (0x6, _, _, _) => Set { x, nn },
            (0x7, _, _, _) => Add { x, nn },
            (0xA, _, _, _) => SetIndex { nnn },
            (0xB, _, _, _) => JumpOffset { nnn, x },
            (0xC, _, _, _) => Random { x, nn },
            (0xD, _, _, _) => Display { x, y, n },
            _ => Unknown(op),
        }
    }
}
