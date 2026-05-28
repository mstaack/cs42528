//! Strongly-typed bit fields for the CS42528 registers.
//!
//! Each multi-bit field is a `#[repr(u8)]` enum whose discriminant equals the raw bit value
//! *as positioned within its field* (i.e. unshifted, LSB-aligned). The driver shifts/masks
//! these into place when writing registers.

/// Converter speed mode — `CODEC_FM[1:0]` and `SAI_FM[1:0]` (reg 0x03).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum FunctionalMode {
    /// Single-speed: 4–50 kHz sample rates.
    Single = 0b00,
    /// Double-speed: 50–100 kHz sample rates.
    Double = 0b01,
    /// Quad-speed: 100–192 kHz sample rates.
    Quad = 0b10,
}

/// Digital serial interface format — `DIF[1:0]` (reg 0x04, bits 7:6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum InterfaceFormat {
    /// Left-justified, up to 24-bit data.
    LeftJustified = 0b00,
    /// I²S, up to 24-bit data (reset default).
    I2s = 0b01,
    /// Right-justified, 16- or 24-bit data (width set by the RJ16 bits).
    RightJustified = 0b10,
}

/// Serial-port clock direction — `CODEC_SP_MS` / `SAI_SP_MS` (reg 0x05).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum MasterSlave {
    /// SCLK/LRCK are inputs (device follows an external clock).
    Slave = 0,
    /// SCLK/LRCK are outputs (device generates the clocks).
    Master = 1,
}

/// Level-change behaviour — `SZC[1:0]` (reg 0x0D, bits 5:4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum VolumeTransition {
    /// Immediate change in one step.
    Immediate = 0b00,
    /// Change on the next signal zero crossing.
    ZeroCross = 0b01,
    /// Soft ramp in 1/8 dB steps (1 dB per 8 LRCK periods).
    SoftRamp = 0b10,
    /// Soft ramp applied on a zero crossing.
    SoftRampZeroCross = 0b11,
}

/// Applied OMCK frequency — `OMCK_FREQ[1:0]` (reg 0x06, bits 5:4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum OmckFreq {
    /// 11.2896 MHz or 12.2880 MHz.
    Mhz11_12 = 0b00,
    /// 16.9344 MHz or 18.4320 MHz.
    Mhz16_18 = 0b01,
    /// 22.5792 MHz or 24.5760 MHz.
    Mhz22_24 = 0b10,
}

/// RMCK divider/multiplier — `RMCK_DIV[1:0]` (reg 0x06, bits 7:6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum RmckDivide {
    /// Divide internal MCLK by 1.
    Div1 = 0b00,
    /// Divide by 2.
    Div2 = 0b01,
    /// Divide by 4.
    Div4 = 0b10,
    /// Multiply by 2.
    Mul2 = 0b11,
}

/// S/PDIF receiver locking mode — `LOCKM[1:0]` (reg 0x24, bits 7:6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum LockMode {
    /// Revision C compatibility mode.
    RevCCompat = 0b00,
    /// Revision D default — improved wideband jitter rejection (reset default).
    RevDDefault = 0b01,
    /// High update-rate phase-detector mode — best converter performance off the PLL clock.
    HighUpdateRate = 0b10,
}

/// Receiver-error audio handling — `HOLD[1:0]` (reg 0x1E, bits 1:0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum HoldMode {
    /// Hold the last valid audio sample.
    HoldLast = 0b00,
    /// Replace the current sample with 0 (mute).
    Mute = 0b01,
    /// Do not change the received audio sample.
    NoChange = 0b10,
}

/// Interrupt pin (INT) signalling — `INT[1:0]` (reg 0x1E, bits 3:2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum InterruptPinMode {
    /// Active high.
    ActiveHigh = 0b00,
    /// Active low.
    ActiveLow = 0b01,
    /// Open drain, active low (needs an external pull-up).
    OpenDrain = 0b10,
}

/// A DAC output channel. Maps to a mute bit (reg 0x0E) and a volume register (0x0F–0x16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DacChannel {
    /// AOUTA1.
    A1,
    /// AOUTB1.
    B1,
    /// AOUTA2.
    A2,
    /// AOUTB2.
    B2,
    /// AOUTA3.
    A3,
    /// AOUTB3.
    B3,
    /// AOUTA4.
    A4,
    /// AOUTB4.
    B4,
}

impl DacChannel {
    /// All eight channels, in volume-register order (A1, B1, A2, B2, A3, B3, A4, B4).
    pub const ALL: [DacChannel; 8] = [
        DacChannel::A1,
        DacChannel::B1,
        DacChannel::A2,
        DacChannel::B2,
        DacChannel::A3,
        DacChannel::B3,
        DacChannel::A4,
        DacChannel::B4,
    ];

    /// Volume control register address for this channel (`reg::VOL_A1` + index).
    pub const fn volume_register(self) -> u8 {
        crate::registers::reg::VOL_A1 + self as u8
    }

    /// Bit mask within the Channel Mute register (reg 0x0E) for this channel.
    ///
    /// Layout (MSB→LSB): B4, A4, B3, A3, B2, A2, B1, A1.
    pub const fn mute_mask(self) -> u8 {
        match self {
            DacChannel::A1 => 1 << 0,
            DacChannel::B1 => 1 << 1,
            DacChannel::A2 => 1 << 2,
            DacChannel::B2 => 1 << 3,
            DacChannel::A3 => 1 << 4,
            DacChannel::B3 => 1 << 5,
            DacChannel::A4 => 1 << 6,
            DacChannel::B4 => 1 << 7,
        }
    }
}

/// Per-port One-Line Mode selection — `ADC_OL[1:0]` (reg 0x04, bits 5:4) and
/// `DAC_OL[1:0]` (reg 0x04, bits 3:2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum OneLineMode {
    /// One-Line Mode disabled — take the format from the `DIF[1:0]` bits.
    Off = 0b00,
    /// One-Line Mode #1.
    OneLine1 = 0b01,
    /// One-Line Mode #2.
    OneLine2 = 0b10,
}

/// ADC serial-port routing & clock selection — `ADC_SP_SEL[1:0]` (reg 0x03, bits 3:2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum AdcSpSel {
    /// ADC data on CX_SDOUT clocked from CODEC_SP; S/PDIF data on SAI_SDOUT.
    CxClockSpdifOnSai = 0b00,
    /// ADC data on CX_SDOUT clocked from SAI_SP; S/PDIF data on SAI_SDOUT.
    CxClockSaiSpdif = 0b01,
    /// ADC data on SAI_SDOUT clocked from SAI_SP; no S/PDIF data available.
    SaiClockNoSpdif = 0b10,
}

/// External-ADC SCLK source for the ADCIN1/2 ports — `EXT_ADC_SCLK` (reg 0x05, bit 7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum ExtAdcSclk {
    /// SAI_SCLK is used as the external ADC SCLK.
    Sai = 0,
    /// CX_SCLK is used as the external ADC SCLK.
    Cx = 1,
}

/// One of the five datasheet-named One-Line Mode configurations (§4.6.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum OlmConfig {
    /// 8 DAC + 6 ADC + 2 S/PDIF, up to 24-bit @ 48 kHz (Fig 16).
    Config1,
    /// 8 DAC or 6 ADC, no S/PDIF, up to 20-bit @ 96 kHz (Fig 17).
    Config2,
    /// 8 DAC + 6 ADC + 2 S/PDIF, up to 20-bit @ 48 kHz (Fig 18).
    Config3,
    /// 8 DAC + 6 ADC, no S/PDIF, decoupled Fs (20-bit ADC / 24-bit DAC @ 48 kHz) (Fig 19).
    Config4,
    /// 8 DAC + 2 ADC + 2 S/PDIF, CODEC_SP & SAI_SP at different Fs, up to 24-bit @ 48 kHz (Fig 20).
    Config5,
}
