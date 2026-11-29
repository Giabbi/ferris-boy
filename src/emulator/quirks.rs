//! Created by Zachary Lebak
//!
//! Defines the different quirk profiles that the emulator supports.
//! 
//! Currently supported quirk profiles:
//!     Vip
//!     Chip48
//!     SuperChip
//!
//! Currently supported quirks:
//!     shift_uses_vy
//!     load_store_increments_i
//!     jump_uses_vx
//!     sprite_wrap
//!     vf_reset
//!     display_wait
//!

// Quirk Profile
/// the different chip8 interpreters
#[derive(Debug, Clone, Copy)]
pub enum QuirkProfile {
    Vip,
    Chip48,
    SuperChip,
}

// Quirks
/// possible quirks each profile can have
#[derive(Debug, Clone, Copy)]
pub struct Quirks {
    pub shift_uses_vy: bool,
    pub load_store_increments_i: bool,
    pub jump_uses_vx: bool,
    pub sprite_wrap: bool,
    pub vf_reset: bool,
    pub display_wait: bool,
}

// Default
/// default quirk profile is Vip
impl Default for Quirks {
    fn default() -> Self {
        Quirks::from_profile(QuirkProfile::Vip)
    }
}

// Impl Quirks
/// create a new quirk struct from a specific profile
impl Quirks {
    pub fn from_profile(profile: QuirkProfile) -> Self {
        match profile {
            // Vip
            QuirkProfile::Vip => Quirks {
                shift_uses_vy: true,
                load_store_increments_i: true,
                jump_uses_vx: false,
                sprite_wrap: false,
                vf_reset: true,
                display_wait: true,
            },
            // Chip48
            QuirkProfile::Chip48 => Quirks {
                shift_uses_vy: false,
                load_store_increments_i: true,
                jump_uses_vx: true,
                sprite_wrap: false,
                vf_reset: false,
                display_wait: false,
            },
            // SuperChip
            QuirkProfile::SuperChip => Quirks {
                shift_uses_vy: false,
                load_store_increments_i: false,
                jump_uses_vx: true,
                sprite_wrap: false,
                vf_reset: false,
                display_wait: false,
            },
        }
    }
}
