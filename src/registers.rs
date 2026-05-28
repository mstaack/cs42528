//! CS42528 register map (datasheet DS586F3, §5–§6).
//!
//! Addresses are 7-bit register indices written into the Memory Address Pointer (MAP).
//! The MAP byte sent on the bus also carries the auto-increment flag in bit 7
//! ([`MAP_INCR`]); the address itself occupies bits 6:0 ([`MAP_ADDR_MASK`]).

/// MAP bit 7: auto-increment the pointer after each byte read/written.
pub const MAP_INCR: u8 = 0x80;
/// MAP bits 6:0: register address mask.
pub const MAP_ADDR_MASK: u8 = 0x7F;

/// Register addresses. See [`reg`] module docs for bit layouts.
pub mod reg {
    /// Chip I.D. and revision (read-only). Bits 7:4 = ID (0xF for CS42528), bits 3:0 = revision.
    pub const CHIP_ID: u8 = 0x01;
    /// Power control. \[PDN_RCVR1, PDN_RCVR0, PDN_ADC, PDN_DAC4..1, PDN\].
    pub const POWER_CTRL: u8 = 0x02;
    /// Functional mode. \[CODEC_FM1:0, SAI_FM1:0, ADC_SP_SEL1:0, DAC_DEM, RCVR_DEM\].
    pub const FUNC_MODE: u8 = 0x03;
    /// Interface formats. \[DIF1:0, ADC_OL1:0, DAC_OL1:0, SAI_RJ16, CODEC_RJ16\].
    pub const INTERFACE_FMT: u8 = 0x04;
    /// Misc control. \[EXT_ADC_SCLK, HIZ_RMCK, (rsvd), FREEZE, FILT_SEL, HPF_FREEZE, CODEC_SP_MS, SAI_SP_MS\].
    pub const MISC_CTRL: u8 = 0x05;
    /// Clock control. \[RMCK_DIV1:0, OMCK_FREQ1:0, PLL_LRCK, SW_CTRL1:0, FRC_PLL_LK\].
    pub const CLOCK_CTRL: u8 = 0x06;
    /// OMCK/PLL_CLK ratio (read-only). Integer.fractional MCLK ratio.
    pub const OMCK_PLL_RATIO: u8 = 0x07;
    /// Receiver status (read-only). \[DigitalSilence, AES_Format2:0, Active_CLK, RVCR_CLK2:0\].
    pub const RVCR_STATUS: u8 = 0x08;
    /// Burst preamble PC byte 0 (read-only).
    pub const BURST_PREAMBLE_PC0: u8 = 0x09;
    /// Burst preamble PC byte 1 (read-only).
    pub const BURST_PREAMBLE_PC1: u8 = 0x0A;
    /// Burst preamble PD byte 0 (read-only).
    pub const BURST_PREAMBLE_PD0: u8 = 0x0B;
    /// Burst preamble PD byte 1 (read-only).
    pub const BURST_PREAMBLE_PD1: u8 = 0x0C;
    /// Volume transition control. \[(rsvd), SNGVOL, SZC1:0, AMUTE, MUTE_SAI_SP, RAMP_UP, RAMP_DN\].
    pub const VOL_TRANSITION: u8 = 0x0D;
    /// Channel mute. \[B4, A4, B3, A3, B2, A2, B1, A1\].
    pub const CHANNEL_MUTE: u8 = 0x0E;

    /// Volume control, channel A1. 0.5 dB steps, 0 to -127 dB; codes < -127 dB act as mute.
    pub const VOL_A1: u8 = 0x0F;
    /// Volume control, channel B1.
    pub const VOL_B1: u8 = 0x10;
    /// Volume control, channel A2.
    pub const VOL_A2: u8 = 0x11;
    /// Volume control, channel B2.
    pub const VOL_B2: u8 = 0x12;
    /// Volume control, channel A3.
    pub const VOL_A3: u8 = 0x13;
    /// Volume control, channel B3.
    pub const VOL_B3: u8 = 0x14;
    /// Volume control, channel A4.
    pub const VOL_A4: u8 = 0x15;
    /// Volume control, channel B4.
    pub const VOL_B4: u8 = 0x16;

    /// Channel invert. \[INV_B4, INV_A4, INV_B3, INV_A3, INV_B2, INV_A2, INV_B1, INV_A1\].
    pub const CHANNEL_INVERT: u8 = 0x17;
    /// Mixing control pair 1 (channels A1 & B1). \[P_A=B, (rsvd), (rsvd), ATAPI4:0\].
    pub const MIX_CTRL_PAIR_1: u8 = 0x18;
    /// Mixing control pair 2 (channels A2 & B2).
    pub const MIX_CTRL_PAIR_2: u8 = 0x19;
    /// Mixing control pair 3 (channels A3 & B3).
    pub const MIX_CTRL_PAIR_3: u8 = 0x1A;
    /// Mixing control pair 4 (channels A4 & B4).
    pub const MIX_CTRL_PAIR_4: u8 = 0x1B;
    /// ADC left channel gain. ±15 dB in 1 dB steps, two's complement (bits 5:0).
    pub const ADC_LGAIN: u8 = 0x1C;
    /// ADC right channel gain. ±15 dB in 1 dB steps, two's complement (bits 5:0).
    pub const ADC_RGAIN: u8 = 0x1D;
    /// Receiver mode control. \[SP_SYNC, (rsvd), DE_EMPH1:0, INT1:0, HOLD1:0\].
    pub const RCVR_MODE_CTRL: u8 = 0x1E;
    /// Receiver mode control 2. \[(rsvd), TMUX2:0, (rsvd), RMUX2:0\].
    pub const RCVR_MODE_CTRL2: u8 = 0x1F;
    /// Interrupt status (read-only). \[UNLOCK, (rsvd), QCH, DETC, DETU, (rsvd), OverFlow, RERR\].
    pub const INT_STATUS: u8 = 0x20;
    /// Interrupt mask.
    pub const INT_MASK: u8 = 0x21;
    /// Interrupt mode MSB.
    pub const INT_MODE_MSB: u8 = 0x22;
    /// Interrupt mode LSB.
    pub const INT_MODE_LSB: u8 = 0x23;
    /// Channel status data buffer control. \[LOCKM1:0, (rsvd x3), BSEL, CAM, CHS\].
    pub const CS_BUFFER_CTRL: u8 = 0x24;
    /// Receiver channel status (read-only). \[AUX3:0, PRO, AUDIO, COPY, ORIG\].
    pub const RCVR_CS_DATA: u8 = 0x25;
    /// Receiver errors (read-only). \[(rsvd), QCRC, CCRC, UNLOCK, V, CONF, BIP, PAR\].
    pub const RCVR_ERRORS: u8 = 0x26;
    /// Receiver errors mask.
    pub const RCVR_ERRORS_MASK: u8 = 0x27;
    /// MUTEC pin control. \[(rsvd x2), MCPolarity, M_AOUTA1, M_AOUTB1, M_AOUTA2/B2, A3/B3, A4/B4\].
    pub const MUTEC_PIN_CTRL: u8 = 0x28;

    /// RXP7/GPO7 pin control. \[Mode1:0, Polarity, Function4:0\].
    pub const RXP_GPO_CTRL_7: u8 = 0x29;
    /// RXP6/GPO6 pin control.
    pub const RXP_GPO_CTRL_6: u8 = 0x2A;
    /// RXP5/GPO5 pin control.
    pub const RXP_GPO_CTRL_5: u8 = 0x2B;
    /// RXP4/GPO4 pin control.
    pub const RXP_GPO_CTRL_4: u8 = 0x2C;
    /// RXP3/GPO3 pin control.
    pub const RXP_GPO_CTRL_3: u8 = 0x2D;
    /// RXP2/GPO2 pin control.
    pub const RXP_GPO_CTRL_2: u8 = 0x2E;
    /// RXP1/GPO1 pin control.
    pub const RXP_GPO_CTRL_1: u8 = 0x2F;

    /// Q-channel subcode byte 0 (read-only). First of 10 contiguous bytes (0x30..=0x39).
    pub const Q_SUBCODE_0: u8 = 0x30;
    /// Q-channel subcode byte 9 (read-only), last of the block.
    pub const Q_SUBCODE_9: u8 = 0x39;
    /// C-bit or U-bit data buffer start (read-only). 24 bytes, 0x3A..=0x51.
    pub const CU_DATA_BUFFER: u8 = 0x3A;
    /// C-bit or U-bit data buffer end (read-only).
    pub const CU_DATA_BUFFER_END: u8 = 0x51;
}

/// Highest valid register address (`CU_DATA_BUFFER_END`). Used for burst-read bounds checks.
pub const MAX_REG: u8 = reg::CU_DATA_BUFFER_END;

/// Read-only registers — writes to these are rejected by the driver.
///
/// Includes the contiguous read-only blocks: Chip ID, OMCK ratio, receiver status,
/// burst preamble (0x09..=0x0C), interrupt status, receiver CS data, receiver errors,
/// Q-subcode (0x30..=0x39) and the C/U data buffer (0x3A..=0x51).
pub fn is_read_only(addr: u8) -> bool {
    matches!(
        addr,
        reg::CHIP_ID
            | reg::OMCK_PLL_RATIO
            | reg::RVCR_STATUS
            | reg::INT_STATUS
            | reg::RCVR_CS_DATA
            | reg::RCVR_ERRORS
    ) || (reg::BURST_PREAMBLE_PC0..=reg::BURST_PREAMBLE_PD1).contains(&addr)
        || (reg::Q_SUBCODE_0..=reg::CU_DATA_BUFFER_END).contains(&addr)
}

/// Power-on / reset default register values, for the registers whose reset state is defined.
///
/// From the datasheet "Register Quick Reference" (§5). Only registers with a meaningful
/// non-zero or notable default are listed; all others reset to `0x00`.
pub mod reset {
    /// `POWER_CTRL` default: PDN=1 (powered down), PDN_RCVR=10.
    pub const POWER_CTRL: u8 = 0x80;
    /// `INTERFACE_FMT` default: DIF=01 (I²S).
    pub const INTERFACE_FMT: u8 = 0x40;
    /// `VOL_TRANSITION` default: AMUTE=1.
    pub const VOL_TRANSITION: u8 = 0x08;
    /// `MIX_CTRL_PAIR_x` default: ATAPI = 01001 (aL→AOUTA, bR→AOUTB).
    pub const MIX_CTRL_PAIR: u8 = 0x09;
    /// `CS_BUFFER_CTRL` default: LOCKM=01 (Revision D default mode).
    pub const CS_BUFFER_CTRL: u8 = 0x40;
    /// `MUTEC_PIN_CTRL` default: all channel-mute mappings enabled (0b0001_1111).
    pub const MUTEC_PIN_CTRL: u8 = 0x1F;
}
