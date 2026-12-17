//! Register addresses of the LSM6DS33 and LSM6DSO.
//!
//! Main-page registers live at the root of this module. Registers that only exist
//! on one chip are tagged `DS33` or `DSO` in their doc comment; where both chips
//! use the same name for different addresses, the name carries a `DS33_` or `DSO_`
//! prefix. The other register banks of the LSM6DSO reuse main-page addresses and
//! are therefore placed in their own submodules.

// `STATUS_SPIAux` of the C++ library is named `STATUS_SPIAUX` here (Rust naming).

pub const FUNC_CFG_ACCESS: u8 = 0x01;

/// DSO
pub const DSO_PIN_CTRL: u8 = 0x02;
/// DSO
pub const PIN_CTRL: u8 = 0x02;

/// DS33
pub const DS33_FIFO_CTRL1: u8 = 0x06;
/// DS33
pub const DS33_FIFO_CTRL2: u8 = 0x07;
/// DS33
pub const DS33_FIFO_CTRL3: u8 = 0x08;
/// DS33
pub const DS33_FIFO_CTRL4: u8 = 0x09;
/// DS33
pub const DS33_FIFO_CTRL5: u8 = 0x0A;

/// DSO
pub const DSO_FIFO_CTRL1: u8 = 0x07;
/// DSO
pub const DSO_FIFO_CTRL2: u8 = 0x08;
/// DSO
pub const DSO_FIFO_CTRL3: u8 = 0x09;
/// DSO
pub const DSO_FIFO_CTRL4: u8 = 0x0A;

/// DS33
pub const ORIENT_CFG_G: u8 = 0x0B;
/// DSO
pub const COUNTER_BDR_REG1: u8 = 0x0B;
/// DSO
pub const COUNTER_BDR_REG2: u8 = 0x0C;
pub const INT1_CTRL: u8 = 0x0D;
pub const INT2_CTRL: u8 = 0x0E;
pub const WHO_AM_I: u8 = 0x0F;
pub const CTRL1_XL: u8 = 0x10;
pub const CTRL2_G: u8 = 0x11;
pub const CTRL3_C: u8 = 0x12;
pub const CTRL4_C: u8 = 0x13;
pub const CTRL5_C: u8 = 0x14;
pub const CTRL6_C: u8 = 0x15;
pub const CTRL7_G: u8 = 0x16;
pub const CTRL8_XL: u8 = 0x17;
pub const CTRL9_XL: u8 = 0x18;
pub const CTRL10_C: u8 = 0x19;
/// DSO
pub const ALL_INT_SRC: u8 = 0x1A;
pub const WAKE_UP_SRC: u8 = 0x1B;
pub const TAP_SRC: u8 = 0x1C;
pub const D6D_SRC: u8 = 0x1D;
pub const STATUS_REG: u8 = 0x1E;
/// DSO
pub const STATUS_SPIAUX: u8 = 0x1E;

pub const OUT_TEMP_L: u8 = 0x20;
pub const OUT_TEMP_H: u8 = 0x21;
pub const OUTX_L_G: u8 = 0x22;
pub const OUTX_H_G: u8 = 0x23;
pub const OUTY_L_G: u8 = 0x24;
pub const OUTY_H_G: u8 = 0x25;
pub const OUTZ_L_G: u8 = 0x26;
pub const OUTZ_H_G: u8 = 0x27;
/// DS33
pub const OUTX_L_XL: u8 = 0x28;
/// DS33
pub const OUTX_H_XL: u8 = 0x29;
/// DS33
pub const OUTY_L_XL: u8 = 0x2A;
/// DS33
pub const OUTY_H_XL: u8 = 0x2B;
/// DS33
pub const OUTZ_L_XL: u8 = 0x2C;
/// DS33
pub const OUTZ_H_XL: u8 = 0x2D;
/// DSO
pub const OUTX_L_A: u8 = 0x28;
/// DSO
pub const OUTX_H_A: u8 = 0x29;
/// DSO
pub const OUTY_L_A: u8 = 0x2A;
/// DSO
pub const OUTY_H_A: u8 = 0x2B;
/// DSO
pub const OUTZ_L_A: u8 = 0x2C;
/// DSO
pub const OUTZ_H_A: u8 = 0x2D;

/// DSO
pub const EMB_FUNC_STATUS_MAINPAGE: u8 = 0x35;
/// DSO
pub const FSM_STATUS_A_MAINPAGE: u8 = 0x36;
/// DSO
pub const FSM_STATUS_B_MAINPAGE: u8 = 0x37;

/// DSO
pub const STATUS_MASTER_MAINPAGE: u8 = 0x39;

pub const FIFO_STATUS1: u8 = 0x3A;
pub const FIFO_STATUS2: u8 = 0x3B;
/// DS33
pub const FIFO_STATUS3: u8 = 0x3C;
/// DS33
pub const FIFO_STATUS4: u8 = 0x3D;
/// DS33
pub const FIFO_DATA_OUT_L: u8 = 0x3E;
/// DS33
pub const FIFO_DATA_OUT_H: u8 = 0x3F;
/// DS33
pub const TIMESTAMP0_REG: u8 = 0x40;
/// DS33
pub const TIMESTAMP1_REG: u8 = 0x41;
/// DS33
pub const TIMESTAMP2_REG: u8 = 0x42;
/// DSO
pub const TIMESTAMP0: u8 = 0x40;
/// DSO
pub const TIMESTAMP1: u8 = 0x41;
/// DSO
pub const TIMESTAMP2: u8 = 0x42;
/// DSO
pub const TIMESTAMP3: u8 = 0x43;

/// DS33
pub const STEP_TIMESTAMP_L: u8 = 0x49;
/// DS33
pub const STEP_TIMESTAMP_H: u8 = 0x4A;
/// DS33 (DSO version in embedded functions regs)
pub const DS33_STEP_COUNTER_L: u8 = 0x4B;
/// DS33
pub const DS33_STEP_COUNTER_H: u8 = 0x4C;

/// DS33
pub const FUNC_SRC: u8 = 0x53;

/// DSO
pub const TAP_CFG0: u8 = 0x56;
/// DSO
pub const TAP_CFG1: u8 = 0x57;
/// DSO
pub const TAP_CFG2: u8 = 0x58;
/// DS33
pub const TAP_CFG: u8 = 0x58;
pub const TAP_THS_6D: u8 = 0x59;
pub const INT_DUR2: u8 = 0x5A;
pub const WAKE_UP_THS: u8 = 0x5B;
pub const WAKE_UP_DUR: u8 = 0x5C;
pub const FREE_FALL: u8 = 0x5D;
pub const MD1_CFG: u8 = 0x5E;
pub const MD2_CFG: u8 = 0x5F;

/// DSO
pub const I3C_BUS_AVB: u8 = 0x62;
/// DSO
pub const INTERNAL_FREQ_FINE: u8 = 0x63;

/// DSO
pub const INT_OIS: u8 = 0x6F;
/// DSO
pub const CTRL1_OIS: u8 = 0x70;
/// DSO
pub const CTRL2_OIS: u8 = 0x71;
/// DSO
pub const CTRL3_OIS: u8 = 0x72;
/// DSO
pub const X_OFS_USR: u8 = 0x73;
/// DSO
pub const Y_OFS_USR: u8 = 0x74;
/// DSO
pub const Z_OFS_USR: u8 = 0x75;
/// DSO
pub const FIFO_DATA_OUT_TAG: u8 = 0x78;
/// DSO
pub const FIFO_DATA_OUT_X_L: u8 = 0x79;
/// DSO
pub const FIFO_DATA_OUT_X_H: u8 = 0x7A;
/// DSO
pub const FIFO_DATA_OUT_Y_L: u8 = 0x7B;
/// DSO
pub const FIFO_DATA_OUT_Y_H: u8 = 0x7C;
/// DSO
pub const FIFO_DATA_OUT_Z_L: u8 = 0x7D;
/// DSO
pub const FIFO_DATA_OUT_Z_H: u8 = 0x7E;

/// LSM6DSO embedded functions registers (bank selected with `FUNC_CFG_ACCESS.EMB_FUNC_REG_ACCESS`).
pub mod emb_func {
    pub const PAGE_SEL: u8 = 0x02;

    pub const EMB_FUNC_EN_A: u8 = 0x04;
    pub const EMB_FUNC_EN_B: u8 = 0x05;

    pub const PAGE_ADDRESS: u8 = 0x08;
    pub const PAGE_VALUE: u8 = 0x09;
    pub const EMB_FUNC_INT1: u8 = 0x0A;
    pub const FSM_INT1_A: u8 = 0x0B;
    pub const FSM_INT1_B: u8 = 0x0C;

    pub const EMB_FUNC_INT2: u8 = 0x0E;
    pub const FSM_INT2_A: u8 = 0x0F;
    pub const FSM_INT2_B: u8 = 0x10;

    pub const EMB_FUNC_STATUS: u8 = 0x12;
    pub const FSM_STATUS_A: u8 = 0x13;
    pub const FSM_STATUS_B: u8 = 0x14;

    pub const PAGE_RW: u8 = 0x17;

    pub const EMB_FUNC_FIFO_CFG: u8 = 0x44;

    pub const FSM_ENABLE_A: u8 = 0x46;
    pub const FSM_ENABLE_B: u8 = 0x47;
    pub const FSM_LONG_COUNTER_L: u8 = 0x48;
    pub const FSM_LONG_COUNTER_H: u8 = 0x49;
    pub const FSM_LONG_COUNTER_CLEAR: u8 = 0x4A;

    pub const FSM_OUTS1: u8 = 0x4C;
    pub const FSM_OUTS2: u8 = 0x4D;
    pub const FSM_OUTS3: u8 = 0x4E;
    pub const FSM_OUTS4: u8 = 0x4F;
    pub const FSM_OUTS5: u8 = 0x50;
    pub const FSM_OUTS6: u8 = 0x51;
    pub const FSM_OUTS7: u8 = 0x52;
    pub const FSM_OUTS8: u8 = 0x53;
    pub const FSM_OUTS9: u8 = 0x54;
    pub const FSM_OUTS10: u8 = 0x55;
    pub const FSM_OUTS11: u8 = 0x56;
    pub const FSM_OUTS12: u8 = 0x57;
    pub const FSM_OUTS13: u8 = 0x58;
    pub const FSM_OUTS14: u8 = 0x59;
    pub const FSM_OUTS15: u8 = 0x5A;
    pub const FSM_OUTS16: u8 = 0x5B;

    pub const EMB_FUNC_ODR_CFG_B: u8 = 0x5F;

    pub const DSO_STEP_COUNTER_L: u8 = 0x62;
    pub const DSO_STEP_COUNTER_H: u8 = 0x63;
    pub const EMB_FUNC_SRC: u8 = 0x64;

    pub const EMB_FUNC_INIT_A: u8 = 0x66;
    pub const EMB_FUNC_INIT_B: u8 = 0x67;
}

/// LSM6DSO embedded advanced features registers, page 0 (accessed indirectly through `PAGE_SEL`/`PAGE_ADDRESS`/`PAGE_VALUE`).
pub mod adv_page0 {
    pub const MAG_SENSITIVITY_L: u8 = 0xBA;
    pub const MAG_SENSITIVITY_H: u8 = 0xBB;

    pub const MAG_OFFX_L: u8 = 0xC0;
    pub const MAG_OFFX_H: u8 = 0xC1;
    pub const MAG_OFFY_L: u8 = 0xC2;
    pub const MAG_OFFY_H: u8 = 0xC3;
    pub const MAG_OFFZ_L: u8 = 0xC4;
    pub const MAG_OFFZ_H: u8 = 0xC5;
    pub const MAG_SI_XX_L: u8 = 0xC6;
    pub const MAG_SI_XX_H: u8 = 0xC7;
    pub const MAG_SI_XY_L: u8 = 0xC8;
    pub const MAG_SI_XY_H: u8 = 0xC9;
    pub const MAG_SI_XZ_L: u8 = 0xCA;
    pub const MAG_SI_XZ_H: u8 = 0xCB;
    pub const MAG_SI_YY_L: u8 = 0xCC;
    pub const MAG_SI_YY_H: u8 = 0xCD;
    pub const MAG_SI_YZ_L: u8 = 0xCE;
    pub const MAG_SI_YZ_H: u8 = 0xCF;
    pub const MAG_SI_ZZ_L: u8 = 0xD0;
    pub const MAG_SI_ZZ_H: u8 = 0xD1;

    pub const MAG_CFG_A: u8 = 0xD4;
    pub const MAG_CFG_B: u8 = 0xD5;
}

/// LSM6DSO embedded advanced features registers, page 1 (accessed indirectly through `PAGE_SEL`/`PAGE_ADDRESS`/`PAGE_VALUE`).
pub mod adv_page1 {
    pub const FSM_LC_TIMEOUT_L: u8 = 0x7A;
    pub const FSM_LC_TIMEOUT_H: u8 = 0x7B;
    pub const FSM_PROGRAMS: u8 = 0x7C;

    pub const FSM_START_ADD_L: u8 = 0x7E;
    pub const FSM_START_ADD_H: u8 = 0x7F;

    pub const PEDO_CMD_REG: u8 = 0x83;
    pub const PEDO_DEB_STEPS_CONF: u8 = 0x84;

    pub const PEDO_SC_DELTAT_L: u8 = 0xD0;
    pub const PEDO_SC_DELTAT_H: u8 = 0xD1;
}

/// LSM6DSO sensor hub registers (bank selected with `FUNC_CFG_ACCESS.SHUB_REG_ACCESS`).
pub mod sensor_hub {
    pub const SENSOR_HUB_1: u8 = 0x02;
    pub const SENSOR_HUB_2: u8 = 0x03;
    pub const SENSOR_HUB_3: u8 = 0x04;
    pub const SENSOR_HUB_4: u8 = 0x05;
    pub const SENSOR_HUB_5: u8 = 0x06;
    pub const SENSOR_HUB_6: u8 = 0x07;
    pub const SENSOR_HUB_7: u8 = 0x08;
    pub const SENSOR_HUB_8: u8 = 0x09;
    pub const SENSOR_HUB_9: u8 = 0x0A;
    pub const SENSOR_HUB_10: u8 = 0x0B;
    pub const SENSOR_HUB_11: u8 = 0x0C;
    pub const SENSOR_HUB_12: u8 = 0x0D;
    pub const SENSOR_HUB_13: u8 = 0x0E;
    pub const SENSOR_HUB_14: u8 = 0x0F;
    pub const SENSOR_HUB_15: u8 = 0x10;
    pub const SENSOR_HUB_16: u8 = 0x11;
    pub const SENSOR_HUB_17: u8 = 0x12;
    pub const SENSOR_HUB_18: u8 = 0x13;
    pub const MASTER_CONFIG: u8 = 0x14;
    pub const SLV0_ADD: u8 = 0x15;
    pub const SLV0_SUBADD: u8 = 0x16;
    pub const SLV0_CONFIG: u8 = 0x17;
    pub const SLV1_ADD: u8 = 0x18;
    pub const SLV1_SUBADD: u8 = 0x19;
    pub const SLV1_CONFIG: u8 = 0x1A;
    pub const SLV2_ADD: u8 = 0x1B;
    pub const SLV2_SUBADD: u8 = 0x1C;
    pub const SLV2_CONFIG: u8 = 0x1D;
    pub const SLV3_ADD: u8 = 0x1E;
    pub const SLV3_SUBADD: u8 = 0x1F;
    pub const SLV3_CONFIG: u8 = 0x20;
    pub const DATAWRITE_SLV0: u8 = 0x21;
    pub const STATUS_MASTER: u8 = 0x22;
}
