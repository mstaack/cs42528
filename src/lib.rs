#![no_std]
#![deny(missing_docs)]
//! `no_std` driver for the Cirrus Logic **CS42528** — a 114 dB, 192 kHz, 8-channel audio CODEC
//! (8× DAC, 2× ADC) with an integrated S/PDIF receiver. Datasheet: DS586F3.
//!
//! This crate drives the **I2C control port** only (the chip also supports SPI, not implemented
//! here). It is generic over any [`embedded_hal::i2c::I2c`] implementation.
//!
//! # Quick start
//! ```no_run
//! # use cs42528::{Cs42528, FunctionalMode, InterfaceFormat, MasterSlave, DacChannel};
//! # fn run<I: embedded_hal::i2c::I2c>(i2c: I) -> Result<(), cs42528::Error<I::Error>> {
//! // AD1=0, AD0=0 -> I2C address 0x4C.
//! let mut codec = Cs42528::new(i2c, false, false);
//! codec.verify_id()?;                                  // confirm we're talking to a CS42528
//! codec.set_interface_format(InterfaceFormat::I2s)?;
//! codec.set_functional_mode(FunctionalMode::Single, FunctionalMode::Single)?;
//! codec.set_master_slave(MasterSlave::Slave, MasterSlave::Slave)?;
//! codec.power_up()?;                                   // clear the PDN bit
//! codec.set_volume_db(DacChannel::A1, -12.0)?;
//! # Ok(()) }
//! ```
//!
//! # Reset & power-up
//! Reset (`RST` pin) and the ~80 ms voltage-reference ramp delay are the caller's
//! responsibility — this driver takes no GPIO or delay dependency. After `RST` goes high and
//! the reference has settled, call [`Cs42528::power_up`] to clear the power-down bit.

use embedded_hal::i2c::I2c;

pub mod fields;
pub mod registers;

pub use fields::{
    AdcSpSel, DacChannel, ExtAdcSclk, FunctionalMode, HoldMode, InterfaceFormat, InterruptPinMode,
    LockMode, MasterSlave, OlmConfig, OmckFreq, OneLineMode, RmckDivide, VolumeTransition,
};
use registers::{reg, MAP_ADDR_MASK, MAP_INCR};

/// Base I2C 7-bit address (AD1=AD0=0). The full address is `0x4C | (AD1 << 1) | AD0`.
pub const I2C_ADDR_BASE: u8 = 0x4C;

/// High nibble of the Chip I.D. register that identifies a CS42528.
pub const CHIP_ID_NIBBLE: u8 = 0xF;

/// Which control-port transaction failed — carried inside [`Error::I2c`] for diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum BusOp {
    /// A single-register write (`[MAP, data]`).
    WriteReg,
    /// A single-register read (write MAP, then read one byte).
    ReadReg,
    /// A multi-register burst read (write MAP with auto-increment, then read N bytes).
    BurstRead,
}

/// Driver error. Every fallible path returns a distinct variant — bus errors carry their source
/// plus the failing transaction's [`BusOp`] and register, and precondition checks fire before any
/// bus traffic.
///
/// `#[non_exhaustive]`: new variants may be added without a breaking change.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[non_exhaustive]
pub enum Error<E> {
    /// Underlying I2C bus error, tagged with the transaction and register involved.
    I2c {
        /// The error returned by the `embedded-hal` I2C implementation.
        source: E,
        /// Which kind of transaction failed.
        op: BusOp,
        /// Register address involved (the MAP target).
        reg: u8,
    },
    /// Chip I.D. nibble (reg 0x01 bits 7:4) was not `0xF`: wrong device, miswired bus, or an
    /// AD0/AD1 address mismatch.
    InvalidChipId {
        /// The full byte read from the Chip I.D. register.
        read: u8,
        /// The high nibble that was expected (`0xF`).
        expected_high_nibble: u8,
    },
    /// `set_volume_db` was given a value outside the supported `-127.0 ..= 0.0` dB window.
    VolumeOutOfRange {
        /// The out-of-range value requested, in dB.
        requested_db: f32,
    },
    /// `set_adc_gain` was given a value outside `-15 ..= 15` dB.
    AdcGainOutOfRange {
        /// The out-of-range value requested, in dB.
        requested_db: i8,
    },
    /// Attempt to write a read-only register.
    ReadOnlyRegister {
        /// The read-only register address that a write was attempted on.
        reg: u8,
    },
    /// A burst read's `start + len` would run past the end of the register space (`0x51`).
    BurstOutOfBounds {
        /// First register of the burst.
        start: u8,
        /// Requested number of bytes.
        len: usize,
    },
    /// `apply_olm_config` was given an ADC/DAC One-Line mode pair that the chosen configuration
    /// forbids (a "not valid" cell in the datasheet OLM matrices).
    InvalidOlmCombination {
        /// The configuration requested.
        cfg: OlmConfig,
        /// The ADC One-Line mode requested.
        adc: OneLineMode,
        /// The DAC One-Line mode requested.
        dac: OneLineMode,
    },
}

impl<E: core::fmt::Display> core::fmt::Display for Error<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Error::I2c { source, op, reg } => write!(
                f,
                "I2C {op:?} transaction on register {reg:#04x} failed: {source}"
            ),
            Error::InvalidChipId {
                read,
                expected_high_nibble,
            } => write!(
                f,
                "invalid chip id {read:#04x}: expected high nibble {expected_high_nibble:#x} (not a CS42528?)"
            ),
            Error::VolumeOutOfRange { requested_db } => {
                write!(f, "volume {requested_db} dB out of range (-127.0..=0.0)")
            }
            Error::AdcGainOutOfRange { requested_db } => {
                write!(f, "ADC gain {requested_db} dB out of range (-15..=15)")
            }
            Error::ReadOnlyRegister { reg } => {
                write!(f, "register {reg:#04x} is read-only")
            }
            Error::BurstOutOfBounds { start, len } => write!(
                f,
                "burst read of {len} bytes from {start:#04x} runs past register space (max {:#04x})",
                registers::MAX_REG
            ),
            Error::InvalidOlmCombination { cfg, adc, dac } => write!(
                f,
                "OLM combination {cfg:?} with ADC {adc:?} / DAC {dac:?} is not valid"
            ),
        }
    }
}

/// CS42528 driver bound to an I2C bus.
pub struct Cs42528<I2C> {
    i2c: I2C,
    addr: u8,
}

impl<I2C, E> Cs42528<I2C>
where
    I2C: I2c<Error = E>,
{
    /// Create a driver, deriving the I2C address from the `AD1`/`AD0` pin strapping
    /// (`0x4C | (ad1 << 1) | ad0`).
    pub fn new(i2c: I2C, ad1: bool, ad0: bool) -> Self {
        let addr = I2C_ADDR_BASE | ((ad1 as u8) << 1) | (ad0 as u8);
        Self { i2c, addr }
    }

    /// Create a driver with an explicit 7-bit I2C address (`0x4C..=0x4F`).
    pub fn new_with_address(i2c: I2C, addr: u8) -> Self {
        Self { i2c, addr }
    }

    /// The 7-bit I2C address in use.
    pub fn address(&self) -> u8 {
        self.addr
    }

    /// Consume the driver and return the underlying I2C bus.
    pub fn release(self) -> I2C {
        self.i2c
    }

    // ---- raw register access ----

    /// Read a single register.
    pub fn read_register(&mut self, register: u8) -> Result<u8, Error<E>> {
        let mut buf = [0u8; 1];
        self.i2c
            .write_read(self.addr, &[register & MAP_ADDR_MASK], &mut buf)
            .map_err(|source| Error::I2c {
                source,
                op: BusOp::ReadReg,
                reg: register,
            })?;
        Ok(buf[0])
    }

    /// Write a single register. Rejects writes to read-only registers before touching the bus.
    pub fn write_register(&mut self, register: u8, value: u8) -> Result<(), Error<E>> {
        if registers::is_read_only(register) {
            return Err(Error::ReadOnlyRegister { reg: register });
        }
        self.i2c
            .write(self.addr, &[register & MAP_ADDR_MASK, value])
            .map_err(|source| Error::I2c {
                source,
                op: BusOp::WriteReg,
                reg: register,
            })
    }

    /// Read-modify-write a register: read it, apply `f`, write back if changed.
    pub fn modify_register(
        &mut self,
        register: u8,
        f: impl FnOnce(u8) -> u8,
    ) -> Result<(), Error<E>> {
        let current = self.read_register(register)?;
        let next = f(current);
        if next != current {
            self.write_register(register, next)?;
        }
        Ok(())
    }

    /// Update only the bits of `register` selected by `mask`, leaving the rest untouched.
    fn update_bits(&mut self, register: u8, mask: u8, value: u8) -> Result<(), Error<E>> {
        self.modify_register(register, |cur| (cur & !mask) | (value & mask))
    }

    /// Burst-read consecutive registers starting at `start` into `buf` (uses MAP auto-increment).
    pub fn read_registers(&mut self, start: u8, buf: &mut [u8]) -> Result<(), Error<E>> {
        let end = (start as usize).checked_add(buf.len());
        match end {
            Some(end) if end <= registers::MAX_REG as usize + 1 => {}
            _ => {
                return Err(Error::BurstOutOfBounds {
                    start,
                    len: buf.len(),
                })
            }
        }
        self.i2c
            .write_read(self.addr, &[(start & MAP_ADDR_MASK) | MAP_INCR], buf)
            .map_err(|source| Error::I2c {
                source,
                op: BusOp::BurstRead,
                reg: start,
            })
    }

    // ---- identity / lifecycle ----

    /// Read the raw Chip I.D. and revision register (0x01).
    pub fn chip_id(&mut self) -> Result<u8, Error<E>> {
        self.read_register(reg::CHIP_ID)
    }

    /// Read the 4-bit chip revision (e.g. `0b0011` = Rev C, `0b0100` = Rev D).
    pub fn revision(&mut self) -> Result<u8, Error<E>> {
        Ok(self.chip_id()? & 0x0F)
    }

    /// Verify the connected device is a CS42528 by checking the I.D. nibble.
    pub fn verify_id(&mut self) -> Result<(), Error<E>> {
        let read = self.chip_id()?;
        if (read >> 4) == CHIP_ID_NIBBLE {
            Ok(())
        } else {
            Err(Error::InvalidChipId {
                read,
                expected_high_nibble: CHIP_ID_NIBBLE,
            })
        }
    }

    /// Leave the low-power state: clear the `PDN` bit (reg 0x02 bit 0).
    pub fn power_up(&mut self) -> Result<(), Error<E>> {
        self.update_bits(reg::POWER_CTRL, 0x01, 0x00)
    }

    /// Enter the low-power state: set the `PDN` bit. Control registers are retained.
    pub fn power_down(&mut self) -> Result<(), Error<E>> {
        self.update_bits(reg::POWER_CTRL, 0x01, 0x01)
    }

    // ---- common configuration ----

    /// Set the speed mode for the CODEC serial port and the Serial Audio Interface port
    /// (reg 0x03, `CODEC_FM[1:0]` bits 7:6, `SAI_FM[1:0]` bits 5:4).
    pub fn set_functional_mode(
        &mut self,
        codec: FunctionalMode,
        sai: FunctionalMode,
    ) -> Result<(), Error<E>> {
        let value = ((codec as u8) << 6) | ((sai as u8) << 4);
        self.update_bits(reg::FUNC_MODE, 0xF0, value)
    }

    /// Set the digital interface format for both serial ports (reg 0x04, `DIF[1:0]` bits 7:6).
    pub fn set_interface_format(&mut self, fmt: InterfaceFormat) -> Result<(), Error<E>> {
        self.update_bits(reg::INTERFACE_FMT, 0xC0, (fmt as u8) << 6)
    }

    /// Set master/slave for the CODEC serial port and the SAI port
    /// (reg 0x05, `CODEC_SP_MS` bit 1, `SAI_SP_MS` bit 0).
    pub fn set_master_slave(
        &mut self,
        codec: MasterSlave,
        sai: MasterSlave,
    ) -> Result<(), Error<E>> {
        let value = ((codec as u8) << 1) | (sai as u8);
        self.update_bits(reg::MISC_CTRL, 0b11, value)
    }

    // ---- volume / mute ----

    /// Set a channel's digital volume in dB. Range `-127.0 ..= 0.0`, quantised to 0.5 dB steps.
    pub fn set_volume_db(&mut self, ch: DacChannel, db: f32) -> Result<(), Error<E>> {
        if !(-127.0..=0.0).contains(&db) {
            return Err(Error::VolumeOutOfRange { requested_db: db });
        }
        // 0.5 dB per step; code 0 = 0 dB, increasing code = more attenuation.
        let code = (-db * 2.0 + 0.5) as u8;
        self.set_volume_raw(ch, code)
    }

    /// Set a channel's raw volume code (0 = 0 dB, +1 per −0.5 dB; codes for < −127 dB act as mute).
    pub fn set_volume_raw(&mut self, ch: DacChannel, code: u8) -> Result<(), Error<E>> {
        self.write_register(ch.volume_register(), code)
    }

    /// Mute or unmute a single DAC channel (reg 0x0E).
    pub fn mute(&mut self, ch: DacChannel, on: bool) -> Result<(), Error<E>> {
        let mask = ch.mute_mask();
        self.update_bits(reg::CHANNEL_MUTE, mask, if on { mask } else { 0 })
    }

    /// Mute or unmute all eight DAC channels at once.
    pub fn mute_all(&mut self, on: bool) -> Result<(), Error<E>> {
        self.write_register(reg::CHANNEL_MUTE, if on { 0xFF } else { 0x00 })
    }

    /// Set the volume/mute transition behaviour (`SZC[1:0]`, reg 0x0D bits 5:4).
    pub fn set_volume_transition(&mut self, t: VolumeTransition) -> Result<(), Error<E>> {
        self.update_bits(reg::VOL_TRANSITION, 0b0011_0000, (t as u8) << 4)
    }

    // ---- ADC ----

    /// Set the ADC left/right input gain in dB (`-15 ..= 15`, 1 dB steps; regs 0x1C/0x1D).
    pub fn set_adc_gain(&mut self, left_db: i8, right_db: i8) -> Result<(), Error<E>> {
        let encode = |db: i8| -> Result<u8, Error<E>> {
            if (-15..=15).contains(&db) {
                Ok((db as u8) & 0x3F) // 6-bit two's complement
            } else {
                Err(Error::AdcGainOutOfRange { requested_db: db })
            }
        };
        let l = encode(left_db)?;
        let r = encode(right_db)?;
        self.write_register(reg::ADC_LGAIN, l)?;
        self.write_register(reg::ADC_RGAIN, r)
    }

    // ---- status ----

    /// Read the interrupt status register (0x20). Reading it clears the latched bits.
    pub fn interrupt_status(&mut self) -> Result<u8, Error<E>> {
        self.read_register(reg::INT_STATUS)
    }

    /// Read the receiver errors register (0x26).
    pub fn receiver_errors(&mut self) -> Result<u8, Error<E>> {
        self.read_register(reg::RCVR_ERRORS)
    }

    // ---- One-Line Mode ----

    /// Set the ADC One-Line Mode (`ADC_OL[1:0]`, reg 0x04 bits 5:4).
    pub fn set_adc_one_line_mode(&mut self, m: OneLineMode) -> Result<(), Error<E>> {
        self.update_bits(reg::INTERFACE_FMT, 0b0011_0000, (m as u8) << 4)
    }

    /// Set the DAC One-Line Mode (`DAC_OL[1:0]`, reg 0x04 bits 3:2).
    pub fn set_dac_one_line_mode(&mut self, m: OneLineMode) -> Result<(), Error<E>> {
        self.update_bits(reg::INTERFACE_FMT, 0b0000_1100, (m as u8) << 2)
    }

    /// Set the ADC serial-port routing/clock selection (`ADC_SP_SEL[1:0]`, reg 0x03 bits 3:2).
    pub fn set_adc_sp_sel(&mut self, s: AdcSpSel) -> Result<(), Error<E>> {
        self.update_bits(reg::FUNC_MODE, 0b0000_1100, (s as u8) << 2)
    }

    /// Select the external-ADC SCLK source (`EXT_ADC_SCLK`, reg 0x05 bit 7).
    pub fn set_ext_adc_sclk(&mut self, src: ExtAdcSclk) -> Result<(), Error<E>> {
        self.update_bits(reg::MISC_CTRL, 0b1000_0000, (src as u8) << 7)
    }

    /// Apply one of the five datasheet-named One-Line Mode configurations (§4.6.4, Figs 16–20).
    ///
    /// Sets the OLM-defining register bits: `ADC_OL`/`DAC_OL` (reg 0x04), `ADC_SP_SEL` (reg 0x03),
    /// `CODEC_SP_MS`/`SAI_SP_MS` (reg 0x05) and `EXT_ADC_SCLK` (reg 0x05). The caller is still
    /// responsible for `DIF`, `CODEC_FM`/`SAI_FM` (speed) and the external clock wiring.
    ///
    /// Where a configuration permits either master or slave on a port, this helper selects
    /// **master**; override afterwards with [`Cs42528::set_master_slave`] if needed. For
    /// `Config5` (whose `ADC_SP_SEL` is flexible) the default `CxClockSpdifOnSai` is used.
    ///
    /// Returns [`Error::InvalidOlmCombination`] if the `(adc, dac)` pair is a "not valid" cell
    /// in the chosen configuration's matrix.
    pub fn apply_olm_config(
        &mut self,
        cfg: OlmConfig,
        adc: OneLineMode,
        dac: OneLineMode,
    ) -> Result<(), Error<E>> {
        if !olm_combination_valid(cfg, adc, dac) {
            return Err(Error::InvalidOlmCombination { cfg, adc, dac });
        }
        let s = OlmSettings::for_config(cfg);

        // reg 0x03: ADC_SP_SEL[3:2].
        self.set_adc_sp_sel(s.adc_sp_sel)?;
        // reg 0x04: ADC_OL[5:4], DAC_OL[3:2].
        self.update_bits(
            reg::INTERFACE_FMT,
            0b0011_1100,
            ((adc as u8) << 4) | ((dac as u8) << 2),
        )?;
        // reg 0x05: EXT_ADC_SCLK[7], CODEC_SP_MS[1], SAI_SP_MS[0].
        self.set_ext_adc_sclk(s.ext_adc_sclk)?;
        self.set_master_slave(s.codec_ms, s.sai_ms)
    }
}

/// Fixed OLM-defining settings for a configuration (master/slave defaults applied where flexible).
struct OlmSettings {
    adc_sp_sel: AdcSpSel,
    codec_ms: MasterSlave,
    sai_ms: MasterSlave,
    ext_adc_sclk: ExtAdcSclk,
}

impl OlmSettings {
    const fn for_config(cfg: OlmConfig) -> Self {
        match cfg {
            OlmConfig::Config1 => OlmSettings {
                adc_sp_sel: AdcSpSel::CxClockSpdifOnSai,
                codec_ms: MasterSlave::Master,
                sai_ms: MasterSlave::Master,
                ext_adc_sclk: ExtAdcSclk::Sai,
            },
            OlmConfig::Config2 => OlmSettings {
                adc_sp_sel: AdcSpSel::SaiClockNoSpdif,
                codec_ms: MasterSlave::Master,
                sai_ms: MasterSlave::Master,
                ext_adc_sclk: ExtAdcSclk::Cx,
            },
            OlmConfig::Config3 => OlmSettings {
                adc_sp_sel: AdcSpSel::CxClockSpdifOnSai,
                codec_ms: MasterSlave::Master,
                sai_ms: MasterSlave::Master, // datasheet: master or slave; default master
                ext_adc_sclk: ExtAdcSclk::Cx,
            },
            OlmConfig::Config4 => OlmSettings {
                adc_sp_sel: AdcSpSel::SaiClockNoSpdif,
                codec_ms: MasterSlave::Master,
                sai_ms: MasterSlave::Master, // datasheet: master or slave; default master
                ext_adc_sclk: ExtAdcSclk::Sai,
            },
            OlmConfig::Config5 => OlmSettings {
                adc_sp_sel: AdcSpSel::CxClockSpdifOnSai, // flexible; default
                codec_ms: MasterSlave::Master,           // master or slave; default master
                sai_ms: MasterSlave::Master,             // master or slave; default master
                ext_adc_sclk: ExtAdcSclk::Sai,
            },
        }
    }
}

/// Validity matrix index for a [`OneLineMode`] (Off=0, OneLine1=1, OneLine2=2).
const fn olm_index(m: OneLineMode) -> usize {
    match m {
        OneLineMode::Off => 0,
        OneLineMode::OneLine1 => 1,
        OneLineMode::OneLine2 => 2,
    }
}

/// Is the `(adc, dac)` One-Line mode pair valid for `cfg`?
///
/// Tables transcribed from datasheet Figs 16–20: rows = ADC mode (Off, OL#1, OL#2),
/// columns = DAC mode (Off, OL#1, OL#2). `true` = valid, `false` = "not valid" (greyed) cell.
const fn olm_combination_valid(cfg: OlmConfig, adc: OneLineMode, dac: OneLineMode) -> bool {
    // [adc_row][dac_col]
    const MATRIX: [[[bool; 3]; 3]; 5] = [
        // Config1 (Fig 16)
        [
            [true, true, false],
            [true, true, false],
            [true, false, true],
        ],
        // Config2 (Fig 17)
        [
            [true, true, false],
            [true, true, false],
            [true, false, false],
        ],
        // Config3 (Fig 18)
        [
            [true, true, false],
            [true, true, false],
            [false, false, false],
        ],
        // Config4 (Fig 19)
        [
            [true, true, true],
            [true, true, true],
            [false, false, false],
        ],
        // Config5 (Fig 20)
        [
            [true, true, false],
            [false, false, false],
            [false, false, false],
        ],
    ];
    let cfg_idx = match cfg {
        OlmConfig::Config1 => 0,
        OlmConfig::Config2 => 1,
        OlmConfig::Config3 => 2,
        OlmConfig::Config4 => 3,
        OlmConfig::Config5 => 4,
    };
    MATRIX[cfg_idx][olm_index(adc)][olm_index(dac)]
}
