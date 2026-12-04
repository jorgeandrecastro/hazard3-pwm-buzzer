// Copyright (C) 2026 Jorge Andre Castro
// GPL-2.0-or-later

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Enable defmt formatting only when the feature is activated.
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum BuzzerError {
    /// Frequency is too low for the hardware (TOP register exceeds 65535).
    FrequencyTooLow,
    /// Frequency is too high or outside the supported audible range.
    FrequencyTooHigh,
}