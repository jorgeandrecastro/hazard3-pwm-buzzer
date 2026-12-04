# hazard3-pwm-buzzer

[![Crates.io](https://img.shields.io/crates/v/hazard3-pwm-buzzer.svg)](https://crates.io/crates/hazard3-pwm-buzzer)
[![Documentation](https://img.shields.io/docsrs/hazard3-pwm-buzzer/latest.svg)](https://docs.rs/hazard3-pwm-buzzer)
[![License](https://img.shields.io/crates/l/hazard3-pwm-buzzer.svg)](LICENSE)

A `no_std`, asynchronous Rust driver for controlling a passive piezoelectric buzzer with hardware PWM.

Designed for the [Embassy](https://embassy.dev) ecosystem, `hazard3-pwm-buzzer` generates tones and melodies on RP2040 and RP2350 devices without busy-waiting by using the native PWM peripheral.

## Features

- Hardware PWM-based tone generation
- 50% PWM duty cycle for clear, efficient output
- Asynchronous playback with `hazard3-time`
- Standard musical note constants for octaves 3 through 6
- Frequency and PWM register-range validation
- `#![forbid(unsafe_code)]` and no standard-library dependency
- RP2350 A2 and B0 feature variants

## Installation

Add the crate and the required RP and time crates to `Cargo.toml`:

```toml
[dependencies]
hazard3-pwm-buzzer = { version = "0.2.0", features = ["rp235xa"] }
hazard3-rp = "0.7"
hazard3-time = "0.5"
```

Select the feature that matches your RP2350 variant:

| Feature | Target |
| --- | --- |
| `rp235xa` | RP2350 A2 |
| `rp235xb` | RP2350 B0 |

No RP2350 feature is enabled by default. The project may require the corresponding feature and RISC-V target when compiling firmware.

## Quick Start

The following example initializes PWM on GP16 and plays A4 (440 Hz) for 500 ms:

```rust
use hazard3_pwm_buzzer::{Buzzer, notes::NOTE_A4};
use hazard3_rp::pwm::{Config, Pwm};

#[embassy_executor::main]
async fn main(_spawner: embassy_executor::Spawner) {
    let p = hazard3_rp::init(Default::default());

    let pwm = Pwm::new_free(p.PWM_CH0, p.PIN_16, Config::default());
    let mut buzzer = Buzzer::new(pwm, 125_000_000);

    if let Err(error) = buzzer.play_note(NOTE_A4, 500).await {
        defmt::error!("Buzzer error: {:?}", error);
    }
}
```

The second argument to `Buzzer::new` is the system clock frequency in Hertz. Passing the wrong clock frequency will produce an incorrect PWM frequency.

## Melodies

Use `SILENCE` (0 Hz) to insert a pause, or stop playback explicitly with `stop()`:

```rust
use hazard3_pwm_buzzer::notes::*;

let melody = [
    (NOTE_C5, 100),
    (SILENCE, 50),
    (NOTE_C5, 100),
    (NOTE_G4, 300),
];

for (frequency, duration_ms) in melody {
    buzzer.play_note(frequency, duration_ms).await?;
}
```

The crate's note module follows 12-tone equal temperament with A4 as 440 Hz.

## PWM Configuration

`apply_frequency()` calculates the PWM counter top value from the configured system clock:

```text
top = (clock_frequency / 16) / requested_frequency
```

The divisor is fixed at 16, and the compare value is set to `top / 2` to produce a 50% duty cycle. Frequencies outside the supported range are rejected.

## Error Handling

The `BuzzerError` enum reports invalid frequencies:

| Variant | Meaning |
| --- | --- |
| `FrequencyTooLow` | The frequency is below 20 Hz or cannot fit the PWM configuration |
| `FrequencyTooHigh` | The frequency is above 20,000 Hz |

For logging support, enable the `defmt` feature and the optional `defmt` dependency feature:

```toml
[dependencies]
hazard3-pwm-buzzer = { version = "0.2.0", features = ["rp235xa", "defmt"] }
```

## Wiring

Connect a passive piezo buzzer as follows:

| Buzzer | RP2350/Pico |
| --- | --- |
| Positive / signal | GP16, or another PWM-capable pin used by the code |
| Negative / ground | GND |

The example uses PWM channel 0 and GP16. Update both values consistently if a different PWM pin is used. Passive piezo elements typically do not require a separate power supply, but a suitable resistor or drive stage may be needed for your hardware.

## Development

Check the library for an RP2350 RISC-V target:

```bash
cargo check --target riscv32imac-unknown-none-elf --features rp235xa
```

Use `rp235xb` instead when building for the RP2350 B0 variant.

## License

This project is licensed under `GPL-2.0-or-later`.

## Author

Developed by Jorge Andre Castro.
