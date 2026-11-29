use super::*;
use crate::rng::FixedRNG;


// New CPU
/// creates a new Ferris8 with fixed rng = 67
fn new_cpu() -> Ferris8 {
    Ferris8::with_parts(Quirks::default(), Box::new(FixedRNG(0x43)))
}


// Run
/// loads opcodes at 0x200 and executes step by step
fn run(c: &mut Ferris8, ops: &[u16]) {
    // unpack bytes array
    let bytes: Vec<u8> = ops.iter()
                            .flat_map(|op| op.to_be_bytes())
                            .collect();

    // load rom into memory
    c.load_rom(&bytes).unwrap();

    // run through ops
    for _ in ops {
        c.step();
    }
}


// LD VX Bytes
/// Checks that register load happens properly, and pc is incremented
#[test]
fn ld_vx_bytes() {
    let mut c = new_cpu();
    run(&mut c, &[0x6A2A]);

    // register loaded
    assert_eq!(c.v[0xA], 0x2A);

    // pc incremented
    assert_eq!(c.pc, 0x202);
}


// Add Byte Wraps
/// checks that adding wraps the number, and that nothing is overwritten
#[test]
fn add_byte_wraps() {
    
}


// Add Regs Sets Carry
/// Checks the wrapped value and carry flag
#[test]
fn add_regs_sets_carry() {

}


// VF Flag Wins
/// checks for proper flag ordering
#[test]
fn vf_flag_wins() {

}


// VF correct borrow
/// checks that vf is 1 when no borrowing happens
#[test]
fn vf_correct_borrow() {

}


// Correct Skip
/// checks that skipping happens properly
#[test]
fn correct_skip() {

}


// Call And Return
/// Calls a function and checks that the return value is correct
#[test]
fn call_and_return() {

}


// Draw Sets and Collides
/// Checks that drawing collides on redraw (DYXN)
/// THIS TEST WILL FAIL WITH QUIRKS THAT USE DISPLAY_WAIT = TRUE
#[test]
fn draw_sets_and_collides() {

}


// Random is Masked
/// Tests that random works properly
#[test]
fn random_is_masked() {

}


// BCD Proper Order
/// Checks that bcd has the proper ordering
#[test]
fn bcd_proper_order() {

}


// Wait for Key Press
/// Checks that waiting for a key blocks until its pressed
#[test]
fn wait_for_key_press() {

}


// Shift Uses VY Quirks
/// Tests that this shift only happens for specific quirks
#[test]
fn shift_uses_vy_quirks() {
    
}