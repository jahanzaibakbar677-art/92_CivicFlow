//! Pure domain rules for CivicFlow: no I/O, so every rule is unit-testable.
pub mod enums;
pub mod finance;
pub mod geo;
pub mod permissions;
pub mod sla;
pub mod workflow;

pub use enums::*;
pub use permissions::Permission;
