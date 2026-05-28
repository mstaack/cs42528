# cs42528

`no_std` Rust driver for the **Cirrus Logic CS42528** — a 114 dB, 192 kHz, 8-channel audio CODEC
(8× DAC, 2× ADC) with an integrated S/PDIF receiver. Datasheet: DS586F3.

- Generic over any [`embedded-hal`](https://docs.rs/embedded-hal) **1.0** `I2c` implementation.
- I2C control port only (the chip's SPI port is not implemented).
- Typed register map and bit fields, verbose error reporting, full One-Line Mode support.
- Optional `defmt` feature for structured logging of the error types.

## Control port

| Property | Value |
|----------|-------|
| Interface | I2C (control port), 100/400 kHz |
| 7-bit address | `0x4C \| (AD1 << 1) \| AD0` → `0x4C`–`0x4F` |
| Register access | Memory Address Pointer (MAP); bit 7 = auto-increment |
| Chip I.D. (reg 0x01) | high nibble `0xF`; revision in low nibble (Rev C = `0x3`, Rev D = `0x4`) |

Reset (`RST`) and the ~80 ms voltage-reference ramp delay are the caller's responsibility — the
driver takes no GPIO or delay dependency. The `PDN` (power-down) bit defaults to **1**; call
[`power_up`](https://docs.rs/cs42528) after reset to start normal operation.

## Usage

```rust,no_run
use cs42528::{Cs42528, FunctionalMode, InterfaceFormat, MasterSlave, DacChannel, VolumeTransition};

fn configure<I: embedded_hal::i2c::I2c>(i2c: I) -> Result<(), cs42528::Error<I::Error>> {
    // AD1=0, AD0=0 -> I2C address 0x4C.
    let mut codec = Cs42528::new(i2c, false, false);

    codec.verify_id()?;                                       // confirm it's a CS42528

    codec.set_interface_format(InterfaceFormat::I2s)?;        // I²S, up to 24-bit
    codec.set_functional_mode(FunctionalMode::Single, FunctionalMode::Single)?; // 4–50 kHz
    codec.set_master_slave(MasterSlave::Slave, MasterSlave::Slave)?;            // external clocks

    codec.set_volume_transition(VolumeTransition::SoftRamp)?; // glitch-free level changes
    codec.power_up()?;                                        // clear PDN

    codec.set_volume_db(DacChannel::A1, -12.0)?;              // 0.5 dB steps, 0..-127 dB
    codec.mute(DacChannel::B1, true)?;
    Ok(())
}
```

### Volume & mute

```rust,no_run
# use cs42528::{Cs42528, DacChannel};
# fn f<I: embedded_hal::i2c::I2c>(codec: &mut Cs42528<I>) -> Result<(), cs42528::Error<I::Error>> {
codec.set_volume_db(DacChannel::A1, -20.0)?;   // -20 dB  (raw code 40)
codec.set_volume_raw(DacChannel::A2, 0x18)?;   // direct register code
codec.mute_all(true)?;                          // mute every DAC channel
codec.mute_all(false)?;
# Ok(()) }
```

### ADC input gain & status

```rust,no_run
# use cs42528::Cs42528;
# fn f<I: embedded_hal::i2c::I2c>(codec: &mut Cs42528<I>) -> Result<(), cs42528::Error<I::Error>> {
codec.set_adc_gain(6, 6)?;                      // +6 dB L/R, range -15..=15 dB
let _irq = codec.interrupt_status()?;           // read (and clear) interrupt status
let _err = codec.receiver_errors()?;            // S/PDIF receiver error flags
# Ok(()) }
```

### One-Line Mode (OLM)

OLM multiplexes multiple channels onto one serial data line. Use the typed config helper or set
the individual fields directly:

```rust,no_run
# use cs42528::{Cs42528, OlmConfig, OneLineMode};
# fn f<I: embedded_hal::i2c::I2c>(codec: &mut Cs42528<I>) -> Result<(), cs42528::Error<I::Error>> {
// Config #1: 8 DAC + 6 ADC + 2 S/PDIF, up to 24-bit @ 48 kHz.
codec.apply_olm_config(OlmConfig::Config1, OneLineMode::OneLine1, OneLineMode::OneLine1)?;
# Ok(()) }
```

Invalid ADC/DAC mode pairs (the "not valid" cells in the datasheet matrices) return
`Error::InvalidOlmCombination` before any bus traffic.

| Config | Channels | Max format | ADC_SP_SEL | EXT_ADC_SCLK |
|--------|----------|-----------|-----------|-------------|
| 1 | 8 DAC + 6 ADC + 2 S/PDIF | 24-bit @ 48 kHz | 00 | SAI |
| 2 | 8 DAC or 6 ADC | 20-bit @ 96 kHz | 10 | CX |
| 3 | 8 DAC + 6 ADC + 2 S/PDIF | 20-bit @ 48 kHz | 00 | CX |
| 4 | 8 DAC + 6 ADC (decoupled Fs) | 20-bit ADC / 24-bit DAC @ 48 kHz | 10 | SAI |
| 5 | 8 DAC + 2 ADC + 2 S/PDIF (diff Fs) | 24-bit @ 48 kHz | 00/01/10 | SAI |

## Using with an embedded-hal 0.2 HAL (e.g. stm32h7xx-hal)

Many MCU HALs (such as `stm32h7xx-hal` 0.16) still expose **embedded-hal 0.2** bus traits. This
driver requires **1.0**. Bridge the gap with
[`embedded-hal-compat`](https://docs.rs/embedded-hal-compat) — no HAL upgrade needed.

```toml
# Cargo.toml (the firmware crate)
embedded-hal-compat = "0.13"
```

```rust,ignore
use embedded_hal_compat::ForwardCompat; // 0.2 -> 1.0 adapter
use cs42528::Cs42528;

// `i2c` is a stm32h7xx-hal I2c<I2C1> implementing embedded-hal 0.2 traits.
let i2c = dp.I2C1.i2c(/* pins, freq, ... */);

// `.forward()` wraps it as an embedded-hal 1.0 `I2c`.
let mut codec = Cs42528::new(i2c.forward(), false, false);
codec.verify_id()?;
```

`I::Error` becomes `embedded_hal_compat::ForwardError<_>`; it still flows through `Error::I2c`.

## Error handling

`Error<E>` is `#[non_exhaustive]` and preserves context:

- `I2c { source, op, reg }` — bus failure, tagged with the transaction and register.
- `InvalidChipId { read, expected_high_nibble }` — wrong device / miswired bus.
- `VolumeOutOfRange`, `AdcGainOutOfRange`, `ReadOnlyRegister`, `BurstOutOfBounds` — precondition
  checks that fire **before** any bus traffic.
- `InvalidOlmCombination { cfg, adc, dac }` — unsupported One-Line mode pairing.

All variants implement `Display`; enable the `defmt` feature for `defmt::Format`.

## Cargo features

- `defmt` — derive `defmt::Format` on `Error` and `BusOp`.

## License

Licensed under either of MIT or Apache-2.0 at your option.
