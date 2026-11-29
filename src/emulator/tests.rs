//! Created by Zachary Lebak
//!
//! Defines a bunch of tests for all the features of the physical emulator,
//! making sure each instruction works properly.
//!


// Packages
use super::*;
use crate::rng::FixedRNG;


// New CPU
/// creates a new Ferris8 with fixed rng = 67
fn new_cpu() -> Ferris8 {
    Ferris8::with_parts(Quirks::default(), Box::new(FixedRNG(0xAB)))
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
    let mut c = new_cpu();

    // preset memory
    c.v[0x1] = 0xFF;
    c.v[0xF] = 7;

    // run
    run(&mut c, &[0x7102]);

    // should wrap
    assert_eq!(c.v[1], 0x01);

    // VF not touched
    assert_eq!(c.v[0xF], 7);
}


// Add Regs Sets Carry
/// Checks the wrapped value and carry flag
#[test]
fn add_regs_sets_carry() {
    let mut c = new_cpu();

    // preset memory
    c.v[1] = 0xF0;
    c.v[2] = 0x20;

    // run
    run(&mut c, &[8124]);

    // wrap value
    assert_eq!(c.v[1], 0x10);

    // wrap flag
    assert_eq!(c.v[0xF], 1);
}


// VF Flag Wins
/// checks for proper flag ordering
#[test]
fn vf_flag_wins() {
    let mut c = new_cpu();

    // preset memory
    c.v[0xF] = 0xFF;
    c.v[1] = 0x01;

    // run
    run(&mut c, &[0x8F14]);

    // proper vf flag
    assert_eq!(c.v[0xF], 1);
}


// VF correct borrow
/// checks that vf is 1 when no borrowing happens
#[test]
fn vf_correct_borrow() {
    // test 1
    let mut c = new_cpu();

    // preset memory
    c.v[1] = 5;
    c.v[2] = 3;

    // run
    run(&mut c, &[0x8125]);

    // proper vf, no borrow needed
    assert_eq!((c.v[1], c.v[0xF]), (2, 1));


    // test 2
    let mut c = new_cpu();

    // preset memory
    c.v[1] = 3;
    c.v[2] = 5;

    // run
    run(&mut c, &[0x8125]);

    // proper vf, borrow needed
    assert_eq!((c.v[1], c.v[0xF]), (0xFE, 0));
}


// Correct Skip
/// checks that skipping happens properly
#[test]
fn correct_skip() {
    // test 1
    let mut c = new_cpu();

    // preset memory
    c.v[1] = 0x42;

    // run
    run(&mut c, &[0x3142]);

    // skips
    assert_eq!(c.pc, 0x204);


    // test 2
    let mut c = new_cpu();

    // preset memory
    c.v[1] = 0x41;

    // run
    run(&mut c, &[0x3142]);

    // doesn't skip
    assert_eq!(c.pc, 0x202);
}


// Call And Return
/// Calls a function and checks that the return value is correct
#[test]
fn call_and_return() {
    let mut c = new_cpu();
    
    // call 0x206
    run(&mut c, &[0x2206]);

    // proper program counter
    assert_eq!(c.pc, 0x206);

    // one entry into stack
    assert_eq!(c.stack.len(), 1);

    // write return istruction
    c.memory[0x206] = 0x00;
    c.memory[0x207] = 0xEE;

    // step 
    c.step();

    // returns back after call
    assert_eq!(c.pc, 0x202);

    // empty stack
    assert!(c.stack.is_empty());
}


// Draw Sets and Collides
/// Checks that drawing collides on redraw (DYXN)
/// THIS TEST WILL FAIL WITH QUIRKS THAT USE DISPLAY_WAIT = TRUE
#[test]
fn draw_sets_and_collides() {
    let mut c = new_cpu();

    // sprite for '0'
    c.i = font::FONT_START as u16;

    // draw 5 rows at (0,0)
    run(&mut c, &[0xD015]);

    // display on
    assert!(c.display[0]);
    assert!(c.display[3]);

    // display off
    assert!(!c.display[4]);

    // nothing overwritten
    assert_eq!(c.v[0xF], 0);

    // do same instruction
    c.pc = 0x200;
    c.step();
    
    // erased all
    assert!(c.display.iter().all(|&p| !p));

    // collision
    assert_eq!(c.v[0xF], 1);
}


// Random is Masked
/// Tests that random works properly
#[test]
fn random_is_masked() {
    let mut c = new_cpu();

    // random
    run(&mut c, &[0xC10F]);

    // proper rng (FixedRNG(0xAB))
    assert_eq!(c.v[1], 0x0B);
}


// BCD Proper Order
/// Checks that bcd has the proper ordering
#[test]
fn bcd_proper_order() {
    let mut c = new_cpu();

    // preset memory
    c.v[3] = 254;
    c.i = 0x300;

    // run
    run(&mut c, &[0xF333]);

    // proper ordering
    assert_eq!(&c.memory[0x300..0x303], &[2, 5, 4]);
}


// Wait for Key Press
/// Checks that waiting for a key blocks until its pressed
#[test]
fn wait_for_key_press() {
    let mut c = new_cpu();

    // run
    run(&mut c, &[0xF20A]);

    // waiting for key press
    assert_eq!(c.pc, 0x200);

    // press key 5 and redo
    c.keys[5] = true;
    c.step();

    // moves past after key press
    assert_eq!(c.v[2], 5);
    assert_eq!(c.pc, 0x202);
}


// Shift Uses VY Quirks
/// Tests that this shift only happens for specific quirks
#[test]
fn shift_uses_vy_quirks() {
    // tests quirk shift true
    let mut q = Quirks::default();
    q.shift_uses_vy = true;
    let mut c = Ferris8::with_parts(q, Box::new(FixedRNG(0)));
    c.v[1] = 0x00;
    c.v[2] = 0x04;
    run(&mut c, &[0x8126]);
    assert_eq!(c.v[1], 0x02);

    // tests quirk shift false
    q.shift_uses_vy = false;
    let mut c = Ferris8::with_parts(q, Box::new(FixedRNG(0)));
    c.v[1] = 0x08;
    c.v[2] = 0x04;
    run(&mut c, &[0x8126]);
    assert_eq!(c.v[1], 0x04);
}