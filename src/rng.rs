//! Created by Zachary Lebak
//!
//! Implements two kinds of randomizers.
//! 
//! SystemRNG -
//!     A basic RNG used the random package
//! 
//! FixedRG -
//!     A fixed number used for testing
//!

// Random Source Trait
/// returns a random byte to the caller
pub trait RandomSource {
    fn next_byte(&mut self) -> u8;
}

// System RNG
/// completely random, uses rand
pub struct SystemRNG;

impl RandomSource for SystemRNG {
    fn next_byte(&mut self) -> u8 {
        rand::random()
    }
}

// Fixed RNG
/// returns the same number, used for testing
pub struct FixedRNG(pub u8);

impl RandomSource for FixedRNG {
    fn next_byte(&mut self) -> u8 {
        self.0
    }
}
