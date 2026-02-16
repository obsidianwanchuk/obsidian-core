//! Gas metering for transaction execution.
//!
//! Every operation in the VM consumes gas. The [`GasCounter`] tracks
//! usage and enforces the per-transaction gas limit.

use std::fmt;

/// Error returned when a transaction exceeds its gas limit.
#[derive(Debug)]
pub struct OutOfGasError {
    /// Gas limit for the transaction.
    pub limit: u64,
    /// Gas used so far.
    pub used: u64,
    /// Gas required for the failed operation.
    pub required: u64,
}

impl fmt::Display for OutOfGasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "out of gas: used={}, required={}, limit={}",
            self.used, self.required, self.limit
        )
    }
}

impl std::error::Error for OutOfGasError {}

/// Tracks gas consumption during transaction execution.
#[derive(Debug)]
pub struct GasCounter {
    limit: u64,
    used: u64,
}

impl GasCounter {
    /// Create a new gas counter with the given limit.
    pub fn new(limit: u64) -> Self {
        Self { limit, used: 0 }
    }

    /// Consume the specified amount of gas.
    ///
    /// # Errors
    ///
    /// Returns [`OutOfGasError`] if the consumption would exceed the limit.
    pub fn consume(&mut self, amount: u64) -> Result<(), OutOfGasError> {
        let new_used = self.used.saturating_add(amount);
        if new_used > self.limit {
            return Err(OutOfGasError {
                limit: self.limit,
                used: self.used,
                required: amount,
            });
        }
        self.used = new_used;
        Ok(())
    }

    /// Return the total gas consumed so far.
    pub fn used(&self) -> u64 {
        self.used
    }

    /// Return the remaining gas.
    pub fn remaining(&self) -> u64 {
        self.limit.saturating_sub(self.used)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gas_counter_tracks_usage() {
        let mut gc = GasCounter::new(100);
        gc.consume(40).unwrap();
        assert_eq!(gc.used(), 40);
        assert_eq!(gc.remaining(), 60);
    }

    #[test]
    fn gas_counter_rejects_overflow() {
        let mut gc = GasCounter::new(100);
        gc.consume(80).unwrap();
        assert!(gc.consume(30).is_err());
    }
}
