// Copyright (C) 2026 Jorge Andre Castro

//! # hazard3-pwm-buzzer
//!
//! Async driver for passive piezo buzzers using the hardware PWM peripherals
//! on RP2040 and RP2350 devices.
//! Optimized for the Embassy asynchronous ecosystem.

#![no_std]
#![forbid(unsafe_code)]

pub mod error;
pub mod notes;

use error::BuzzerError;
use hazard3_rp::pwm::{Config, Pwm};
use hazard3_time::Timer;

/// Driver for passive piezoelectric buzzers.
pub struct Buzzer<'d> {
    pwm: Pwm<'d>,
    clock_freq: u32,
}

impl<'d> Buzzer<'d> {
    /// Creates a new buzzer driver.
    ///
    /// `clock_freq` is the system clock frequency (for example, `125_000_000`
    /// for a 125 MHz clock).
    pub fn new(pwm: Pwm<'d>, clock_freq: u32) -> Self {
        Self { pwm, clock_freq }
    }

    /// Plays a tone at a precise frequency (Hz) for a duration (ms).
    pub async fn play_note(&mut self, freq: u32, duration_ms: u64) -> Result<(), BuzzerError> {
        if freq == 0 {
            self.stop();
        } else {
            self.apply_frequency(freq)?;
        }

        Timer::after_millis(duration_ms).await;
        self.stop();
        Ok(())
    }

    /// Applies a frequency to the PWM peripheral without blocking execution.
    pub fn apply_frequency(&mut self, freq: u32) -> Result<(), BuzzerError> {
        // Human hearing limits and hardware protection.
        if freq < 20 {
            return Err(BuzzerError::FrequencyTooLow);
        }
        if freq > 20_000 {
            return Err(BuzzerError::FrequencyTooHigh);
        }

        let mut config = Config::default();

        // Frequency calculation: freq = clock / (div * top).
        // With divider_x16, a value of `DIV * 16` represents a divider of `DIV`.
        const DIV: u32 = 16;
        config.divider_x16 = ((DIV as u16) * 16).into();
        config.enable = true;

        let top = (self.clock_freq / DIV) / freq;

        // Check the 16-bit TOP register limits.
        if top > 0xFFFF || top == 0 {
            return Err(BuzzerError::FrequencyTooLow);
        }

        config.top = top as u16;
        config.compare_a = (top / 2) as u16; // 50% duty cycle.

        self.pwm.set_config(&config);
        Ok(())
    }

    /// Stops the PWM signal immediately.
    pub fn stop(&mut self) {
        let mut config = Config::default();
        config.enable = false;
        config.compare_a = 0;
        self.pwm.set_config(&config);
    }
}