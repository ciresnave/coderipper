/// A port range.
///
/// # Invariants
///
/// `low` is never above `high`.
pub struct PortRange {
    low: u16,
    high: u16,
}

impl PortRange {
    pub fn new(low: u16, high: u16) -> Option<Self> {
        if low > high {
            return None;
        }
        Some(Self { low, high })
    }
}

/// A scale-invariant descriptor.
pub struct Descriptor;

/// The cap is a soft target and not an
/// invariant: a burst may exceed it.
pub struct Cap;

fn main() {}
