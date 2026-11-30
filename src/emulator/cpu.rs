//! Created by Zachary Lebak
//!
//! This file defines the execution and step function of the execution loop
//! for the Ferris8 object.
//!

#![allow(dead_code)] // REMOVE THIS WHEN CPU USES EVERYTHING

// Packages
use super::instruction::Instr;
use crate::Ferris8;

// Ferris8
impl Ferris8 {
    // Step
    /// Execute the next instruction
    pub fn step(&mut self) {
        let opcode = self.fetch();

        use Instr::*;

        match Instr::from(opcode) {
            ClearScreen => self.clear_screen(),            // Clear Screen
            Jump { nnn } => self.jump(nnn),                // Jump
            Return => self.ret(),                          // Return
            Call { nnn } => self.call(nnn),                // Call
            Equals { x, nn } => self.equals(x, nn),        // Equals
            NotEquals { x, nn } => self.not_equals(x, nn), // Not Equals
            EqualsReg { x, y } => self.equals_reg(x, y),   // Equals Reg
            NotEqualsReg { x, y } => self.not_equals_reg(x, y), // Not Equals Reg
            Set { x, nn } => self.set(x, nn),              // Set
            Add { x, nn } => self.add(x, nn),              // Add
            SetReg { x, y } => self.set_reg(x, y),         // Set Reg
            BinOrReg { x, y } => self.bin_or_reg(x, y),    // Bin Or Reg
            BinAndReg { x, y } => self.bin_and_reg(x, y),  // Bin And Reg
            LogXorReg { x, y } => self.log_xor_reg(x, y),  // Log Xor Reg
            AddReg { x, y } => self.add_reg(x, y),         // Add Reg
            XSubYReg { x, y } => self.x_sub_y_reg(x, y),   // X Sub Y Reg
            YSubXReg { x, y } => self.y_sub_x_reg(x, y),   // Y Sub X Reg
            RightShift { x, y } => self.right_shift(x, y), // Right Shift
            LeftShift { x, y } => self.left_shift(x, y),   // Left Shift
            SetIndex { nnn } => self.set_index(nnn),       // Set Index
            JumpOffset { nnn, x } => self.jump_offset(nnn, x), // Jump Offset
            Random { x, nn } => self.random(x, nn),        // Random
            Display { x, y, n } => self.display(x, y, n),  // Display
            SkipPressed { x } => self.skip_pressed(x),     // Skip Pressed
            SkipNotPressed { x } => self.skip_not_pressed(x), // Skip Not Pressed
            GetDelayTimer { x } => self.get_delay_timer(x), // Get Delay Timer
            SetDelayTimer { x } => self.set_delay_timer(x), // Set Delay Timer
            SetSoundTimer { x } => self.set_sound_timer(x), // Set Sound Timer
            AddIndex { x } => self.add_index(x),           // Add Index
            GetKey { x } => self.get_key(x),               // Get Key
            FontChar { x } => self.font_char(x),           // Font Char
            Bcd { x } => self.bcd(x),                      // Bcd
            RegToMemory { x } => self.reg_to_memory(x),    // Reg To Memory
            MemoryToReg { x } => self.memory_to_reg(x),    // Memory To Reg
            Unknown(op) => eprintln!("Unknown opcode found! (op: {:04X})", op), // Unknown
        }
    }

    /* Functions from here on are helper functions used to execute specific opcodes. */

    // Clear Screen
    /// Sets all the display pixels to off
    fn clear_screen(&mut self) {}

    // Jump
    /// Jumps to a specific memory location
    fn jump(&mut self, nnn: u16) {}

    // Ret
    /// Returns from a subroutine
    fn ret(&mut self) {}

    // Call
    /// calls a new subroutine
    fn call(&mut self, nnn: u16) {}

    // Equals
    /// Skips the next instruction if VX == NN
    fn equals(&mut self, x: u8, nn: u8) {}

    // Not Equals
    /// Skips the next instruction if VX != NN
    fn not_equals(&mut self, x: u8, nn: u8) {}

    // Equals Reg
    /// Skips the next instruction if VX == VY
    fn equals_reg(&mut self, x: u8, y: u8) {}

    // Not Equals Reg
    /// skips the next instruction if VX != VY
    fn not_equals_reg(&mut self, x: u8, y: u8) {}

    // Set
    /// Sets VX to NN
    fn set(&mut self, x: u8, nn: u8) {}

    // Add
    /// Adds NN to VX
    fn add(&mut self, x: u8, nn: u8) {}

    // Set Reg
    /// Sets VX to the value of VY
    fn set_reg(&mut self, x: u8, y: u8) {}

    // Bin Or Reg
    /// Sets VX to the outcome of VX | VY
    fn bin_or_reg(&mut self, x: u8, y: u8) {}

    // Bin And Reg
    /// Sets VX to the outcome of VX & VY
    fn bin_and_reg(&mut self, x: u8, y: u8) {}

    // Log Xor Reg
    /// Sets VX to the outcome of VX ^ VY
    fn log_xor_reg(&mut self, x: u8, y: u8) {}

    // Add Reg
    /// Sets VX to VX + VY
    fn add_reg(&mut self, x: u8, y: u8) {}

    // X Sub Y Reg
    /// Sets VX to the outcome of VX - VY
    fn x_sub_y_reg(&mut self, x: u8, y: u8) {}

    // Y Sub X Reg
    /// Sets VX to the outcome of VY - VX
    fn y_sub_x_reg(&mut self, x: u8, y: u8) {}

    // Right Shift
    /// Shifts the value of VX one bit to the right
    ///
    /// Depending on quirk profile, value of VY is put into VX first,
    /// or is completely ignored
    fn right_shift(&mut self, x: u8, y: u8) {}

    // Left Shift
    /// Shifts the value of VX one bit to the left
    ///
    /// Depending on quirk profile, value of VY is put into VY first,
    /// or is completely ignored
    fn left_shift(&mut self, x: u8, y: u8) {}

    // Set Index
    /// Sets the index register to NNN
    fn set_index(&mut self, nnn: u16) {}

    // Jump Offset
    /// Either jumps to address NNN + V0 or
    /// NNN + VX, depending on quirk profile
    fn jump_offset(&mut self, nnn: u16, x: u8) {}

    // Random
    /// Generates a random number, binary ANDs with NN,
    /// and sets result in VX
    fn random(&mut self, x: u8, nn: u8) {}

    // Display
    /// Draws an N pixel tall sprite from memory location that
    /// I index register is holding, at X coord VX and
    /// Y coord VY.
    ///
    /// All pixels that are on in sprite will flip pixels on screen
    /// that it is drawn to. If any pixels were turned off, VF
    /// register is set to 1, otherwise 0.
    fn display(&mut self, x: u8, y: u8, n: u8) {}

    // Skip Pressed
    /// Skips the next instruction if the key corresponding to
    /// VX is pressed
    fn skip_pressed(&mut self, x: u8) {}

    // Skip Not Pressed
    /// Skips the next instruction if the key corresponding to
    /// VX is not pressed
    fn skip_not_pressed(&mut self, x: u8) {}

    // Get Delay Timer
    /// Sets VX to the value of the delay timer
    fn get_delay_timer(&mut self, x: u8) {}

    // Set Delay Timer
    /// Sets the delay timer to VX
    fn set_delay_timer(&mut self, x: u8) {}

    // Set Sound Timer
    /// Sets the sound timer to VX
    fn set_sound_timer(&mut self, x: u8) {}

    // Add Index
    /// Adds VX to the index register
    ///
    /// Depending on the quirk profile, VF may be set
    /// for overflow
    fn add_index(&mut self, x: u8) {}

    // Get Key
    /// Waits until there is input, then sets VX to
    /// the corresponding value of the key pressed
    fn get_key(&mut self, x: u8) {}

    // Font Char
    /// Sets the index register to the address of the
    /// hexadecimal character in VX
    fn font_char(&mut self, x: u8) {}

    // Bcd
    /// Converts VX to three decimal digits and stores in memory
    /// at address in index register
    ///
    /// Ex: VX = 156 -> I(1), I+1(5), I+2(6)
    fn bcd(&mut self, x: u8) {}

    // Reg To Memory
    /// Stores the values in each register into memory
    /// at the address in index register
    ///
    /// V0 -> I, V1 -> I+1, ..., VX -> I+X
    ///
    /// Depending on the quirk profile, I may be overwritten
    /// to the end of written memory (I+X+1)
    fn reg_to_memory(&mut self, x: u8) {}

    // Memory To Reg
    /// Does the opposite of reg_to_memory, putting memory
    /// into each register
    ///
    /// I -> V0, I+1 -> V1, ..., I+X -> VX
    ///
    /// Depending on the quirk profile, I may be overwritten
    /// to the end of read memory (I+X+1)
    fn memory_to_reg(&mut self, x: u8) {}
}
