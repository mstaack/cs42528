//! Behavioural tests driving the CS42528 driver against a mocked I2C bus.

use cs42528::{
    fields::OneLineMode, BusOp, Cs42528, DacChannel, Error, OlmConfig,
};
use embedded_hal::i2c::ErrorKind;
use embedded_hal_mock::eh1::i2c::{Mock, Transaction};

const ADDR: u8 = 0x4C;

#[test]
fn address_from_pins() {
    let i2c = Mock::new(&[]);
    let dev = Cs42528::new(i2c, true, false); // AD1=1, AD0=0
    assert_eq!(dev.address(), 0x4E);
    dev.release().done();
}

#[test]
fn write_register_emits_map_and_data() {
    let expected = [Transaction::write(ADDR, vec![0x0D, 0xAB])];
    let i2c = Mock::new(&expected);
    let mut dev = Cs42528::new(i2c, false, false);
    dev.write_register(0x0D, 0xAB).unwrap();
    dev.release().done();
}

#[test]
fn read_register_uses_write_read() {
    let expected = [Transaction::write_read(ADDR, vec![0x01], vec![0xF4])];
    let i2c = Mock::new(&expected);
    let mut dev = Cs42528::new(i2c, false, false);
    assert_eq!(dev.read_register(0x01).unwrap(), 0xF4);
    dev.release().done();
}

#[test]
fn verify_id_accepts_correct_nibble() {
    let i2c = Mock::new(&[Transaction::write_read(ADDR, vec![0x01], vec![0xF4])]);
    let mut dev = Cs42528::new(i2c, false, false);
    dev.verify_id().unwrap();
    dev.release().done();
}

#[test]
fn verify_id_rejects_wrong_device() {
    let i2c = Mock::new(&[Transaction::write_read(ADDR, vec![0x01], vec![0x34])]);
    let mut dev = Cs42528::new(i2c, false, false);
    match dev.verify_id() {
        Err(Error::InvalidChipId { read: 0x34, expected_high_nibble: 0xF }) => {}
        other => panic!("expected InvalidChipId, got {other:?}"),
    }
    dev.release().done();
}

#[test]
fn set_volume_db_matches_datasheet_table() {
    // -20 dB -> code 40 (Table 15), written to A1 volume register 0x0F.
    let i2c = Mock::new(&[Transaction::write(ADDR, vec![0x0F, 40])]);
    let mut dev = Cs42528::new(i2c, false, false);
    dev.set_volume_db(DacChannel::A1, -20.0).unwrap();
    dev.release().done();
}

#[test]
fn set_volume_db_out_of_range_does_not_touch_bus() {
    let i2c = Mock::new(&[]); // no transactions expected
    let mut dev = Cs42528::new(i2c, false, false);
    match dev.set_volume_db(DacChannel::A1, 5.0) {
        Err(Error::VolumeOutOfRange { requested_db }) => assert_eq!(requested_db, 5.0),
        other => panic!("expected VolumeOutOfRange, got {other:?}"),
    }
    dev.release().done();
}

#[test]
fn write_to_read_only_register_is_rejected_before_bus() {
    let i2c = Mock::new(&[]); // chip id is read-only -> no bus traffic
    let mut dev = Cs42528::new(i2c, false, false);
    match dev.write_register(0x01, 0x00) {
        Err(Error::ReadOnlyRegister { reg: 0x01 }) => {}
        other => panic!("expected ReadOnlyRegister, got {other:?}"),
    }
    dev.release().done();
}

#[test]
fn bus_error_carries_op_and_register() {
    let i2c = Mock::new(&[
        Transaction::write(ADDR, vec![0x0D, 0xAB]).with_error(ErrorKind::Other)
    ]);
    let mut dev = Cs42528::new(i2c, false, false);
    match dev.write_register(0x0D, 0xAB) {
        Err(Error::I2c { op: BusOp::WriteReg, reg: 0x0D, .. }) => {}
        other => panic!("expected I2c write error on 0x0D, got {other:?}"),
    }
    dev.release().done();
}

#[test]
fn set_dac_one_line_mode_preserves_other_bits() {
    // read 0x04 = 0x00, set DAC_OL[3:2]=01 -> write 0x04.
    let i2c = Mock::new(&[
        Transaction::write_read(ADDR, vec![0x04], vec![0x00]),
        Transaction::write(ADDR, vec![0x04, 0b0000_0100]),
    ]);
    let mut dev = Cs42528::new(i2c, false, false);
    dev.set_dac_one_line_mode(OneLineMode::OneLine1).unwrap();
    dev.release().done();
}

#[test]
fn invalid_olm_combination_rejected_without_bus() {
    // In Config1 (Fig 16), ADC One-Line #2 with DAC One-Line #1 is a "not valid" cell.
    let i2c = Mock::new(&[]);
    let mut dev = Cs42528::new(i2c, false, false);
    match dev.apply_olm_config(OlmConfig::Config1, OneLineMode::OneLine2, OneLineMode::OneLine1) {
        Err(Error::InvalidOlmCombination {
            cfg: OlmConfig::Config1,
            adc: OneLineMode::OneLine2,
            dac: OneLineMode::OneLine1,
        }) => {}
        other => panic!("expected InvalidOlmCombination, got {other:?}"),
    }
    dev.release().done();
}

#[test]
fn apply_olm_config1_writes_expected_bits() {
    // Config1 + ADC OL#1 + DAC OL#1:
    //  set_adc_sp_sel(00): read 0x03=0x00 -> unchanged, no write
    //  set reg 0x04 ADC_OL/DAC_OL: read 0x04=0x40(I2S) -> write 0x54
    //  set_ext_adc_sclk(Sai=0): read 0x05=0x00 -> unchanged, no write
    //  set_master_slave(Master,Master): read 0x05=0x00 -> write 0x03
    let i2c = Mock::new(&[
        Transaction::write_read(ADDR, vec![0x03], vec![0x00]),
        Transaction::write_read(ADDR, vec![0x04], vec![0x40]),
        Transaction::write(ADDR, vec![0x04, 0x54]),
        Transaction::write_read(ADDR, vec![0x05], vec![0x00]),
        Transaction::write_read(ADDR, vec![0x05], vec![0x00]),
        Transaction::write(ADDR, vec![0x05, 0x03]),
    ]);
    let mut dev = Cs42528::new(i2c, false, false);
    dev.apply_olm_config(OlmConfig::Config1, OneLineMode::OneLine1, OneLineMode::OneLine1)
        .unwrap();
    dev.release().done();
}
