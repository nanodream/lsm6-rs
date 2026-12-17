//! Driver for ST's LSM6DS33 and LSM6DSO 3D accelerometer and gyro over I²C,
//! built on the I²C support of [`rppal`] (Raspberry Pi and other Linux boards).
//!
//! This is a Rust port of Pololu's `LSM6` Arduino library (`LSM6.h` / `LSM6.cpp`).
//!
//! ```no_run
//! use lsm6::{Lsm6, DeviceType, Sa0State};
//!
//! # fn main() -> Result<(), lsm6::Error> {
//! let mut imu = Lsm6::with_default_bus()?;          // /dev/i2c-1
//! imu.init(DeviceType::Auto, Sa0State::Auto)?;     // detect chip and address
//! imu.enable_default()?;
//! loop {
//!     imu.read()?;
//!     println!("A: {:6} {:6} {:6}  G: {:6} {:6} {:6}",
//!              imu.a.x, imu.a.y, imu.a.z, imu.g.x, imu.g.y, imu.g.z);
//!     std::thread::sleep(std::time::Duration::from_millis(100));
//! }
//! # }
//! ```

use std::fmt;

use rppal::i2c::I2c;

pub mod registers;
mod vector;

pub use vector::Vector;

use registers::{CTRL1_XL, CTRL2_G, CTRL3_C, OUTX_L_G, OUTX_L_XL, WHO_AM_I};

// 7-bit I²C addresses. Both chips share the same pair of addresses.
const DS33_SA0_HIGH_ADDRESS: u16 = 0b110_1011;
const DS33_SA0_LOW_ADDRESS: u16 = 0b110_1010;
const DSO_SA0_HIGH_ADDRESS: u16 = 0b110_1011;
const DSO_SA0_LOW_ADDRESS: u16 = 0b110_1010;

const DS33_WHO_ID: u8 = 0x69;
const DSO_WHO_ID: u8 = 0x6C;

/// Type of LSM6 chip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceType {
    /// LSM6DS33
    Ds33,
    /// LSM6DSO
    Dso,
    /// Detect automatically (only meaningful as an argument to [`Lsm6::init`]).
    Auto,
}

/// State of the SA0 pin, which sets the least significant bit of the I²C address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sa0State {
    Low,
    High,
    /// Detect automatically.
    Auto,
}

/// Errors returned by the driver.
#[derive(Debug)]
pub enum Error {
    /// Error reported by the I²C bus (replaces `last_status` of the C++ library).
    I2c(rppal::i2c::Error),
    /// [`Lsm6::init`] could not identify the device type and/or SA0 state.
    NotDetected,
    /// The operation requires a successful call to [`Lsm6::init`] first.
    NotInitialized,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::I2c(e) => write!(f, "I2C error: {e}"),
            Error::NotDetected => f.write_str("LSM6 device not detected"),
            Error::NotInitialized => f.write_str("LSM6 not initialized (call init() first)"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::I2c(e) => Some(e),
            _ => None,
        }
    }
}

impl From<rppal::i2c::Error> for Error {
    fn from(e: rppal::i2c::Error) -> Self {
        Error::I2c(e)
    }
}

/// Result type of the driver.
pub type Result<T> = std::result::Result<T, Error>;

/// LSM6DS33 / LSM6DSO accelerometer and gyro.
pub struct Lsm6 {
    /// Last values read from the accelerometer (raw, units depend on full scale).
    pub a: Vector<i16>,
    /// Last values read from the gyro (raw, units depend on full scale).
    pub g: Vector<i16>,

    bus: I2c,
    device: DeviceType,
    address: Option<u16>,
}

impl Lsm6 {
    /// Creates a driver using the given I²C bus. Call [`init`](Self::init) next.
    pub fn new(bus: I2c) -> Self {
        Self {
            a: Vector::default(),
            g: Vector::default(),
            bus,
            device: DeviceType::Auto,
            address: None,
        }
    }

    /// Creates a driver on the default I²C bus of the Raspberry Pi (`/dev/i2c-1`),
    /// the equivalent of `Wire` on Arduino.
    pub fn with_default_bus() -> Result<Self> {
        Ok(Self::new(I2c::new()?))
    }

    /// Replaces the I²C bus used by this driver.
    pub fn set_bus(&mut self, bus: I2c) -> Result<()> {
        self.bus = bus;
        if let Some(address) = self.address {
            self.bus.set_slave_address(address)?;
        }
        Ok(())
    }

    /// Returns the I²C bus used by this driver.
    pub fn bus(&self) -> &I2c {
        &self.bus
    }

    /// Returns the I²C bus used by this driver, mutably.
    pub fn bus_mut(&mut self) -> &mut I2c {
        &mut self.bus
    }

    /// Releases the I²C bus.
    pub fn into_bus(self) -> I2c {
        self.bus
    }

    /// Initializes the driver for the given device type and SA0 state.
    ///
    /// Unless both are specified, the device is auto-detected by probing the
    /// `WHO_AM_I` register at each candidate address. Returns
    /// [`Error::NotDetected`] if detection fails.
    pub fn init(&mut self, mut device: DeviceType, mut sa0: Sa0State) -> Result<()> {
        // perform auto-detection unless device type and SA0 state were both specified
        if device == DeviceType::Auto || sa0 == Sa0State::Auto {
            // check for LSM6DS33 if device is unidentified or was specified to be this type
            if matches!(device, DeviceType::Auto | DeviceType::Ds33) {
                if sa0 != Sa0State::Low
                    && self.test_reg(DS33_SA0_HIGH_ADDRESS, WHO_AM_I) == Some(DS33_WHO_ID)
                {
                    sa0 = Sa0State::High;
                    device = DeviceType::Ds33;
                } else if sa0 != Sa0State::High
                    && self.test_reg(DS33_SA0_LOW_ADDRESS, WHO_AM_I) == Some(DS33_WHO_ID)
                {
                    sa0 = Sa0State::Low;
                    device = DeviceType::Ds33;
                }
            }

            // check for LSM6DSO if device is unidentified or was specified to be this type
            if matches!(device, DeviceType::Auto | DeviceType::Dso) {
                if sa0 != Sa0State::Low
                    && self.test_reg(DSO_SA0_HIGH_ADDRESS, WHO_AM_I) == Some(DSO_WHO_ID)
                {
                    sa0 = Sa0State::High;
                    device = DeviceType::Dso;
                } else if sa0 != Sa0State::High
                    && self.test_reg(DSO_SA0_LOW_ADDRESS, WHO_AM_I) == Some(DSO_WHO_ID)
                {
                    sa0 = Sa0State::Low;
                    device = DeviceType::Dso;
                }
            }

            // make sure device and SA0 were successfully detected
            if device == DeviceType::Auto || sa0 == Sa0State::Auto {
                // probing changed the slave address: restore the previous one, if any
                if let Some(previous) = self.address {
                    self.bus.set_slave_address(previous)?;
                }
                return Err(Error::NotDetected);
            }
        }

        let high = sa0 == Sa0State::High;
        let address = match device {
            DeviceType::Ds33 if high => DS33_SA0_HIGH_ADDRESS,
            DeviceType::Ds33 => DS33_SA0_LOW_ADDRESS,
            DeviceType::Dso if high => DSO_SA0_HIGH_ADDRESS,
            DeviceType::Dso => DSO_SA0_LOW_ADDRESS,
            DeviceType::Auto => unreachable!("device type resolved above"),
        };

        self.bus.set_slave_address(address)?;
        self.device = device;
        self.address = Some(address);
        Ok(())
    }

    /// Returns the device type specified to or detected by [`init`](Self::init)
    /// ([`DeviceType::Auto`] before a successful `init`).
    pub fn device_type(&self) -> DeviceType {
        self.device
    }

    /// Returns the 7-bit I²C address in use, if initialized.
    pub fn address(&self) -> Option<u16> {
        self.address
    }

    /// Enables the accelerometer and gyro with a consistent set of default settings:
    ///
    /// - full scales reset to their power-on values: ±2 g for the accelerometer and
    ///   245 dps (DS33) / 250 dps (DSO) for the gyro;
    /// - 1.66 kHz (high performance) output data rate for both sensors (the ODR at
    ///   which the electrical characteristics are specified in the LSM6DS33 datasheet);
    /// - automatic increment of the register address during multi-byte access.
    ///
    /// Other settings held in the written registers are reset as well.
    pub fn enable_default(&mut self) -> Result<()> {
        self.check_init()?;

        // Accelerometer
        // 0x80 = 0b10000000
        // ODR = 1000 (1.66 kHz (high performance)); FS_XL = 00 (+/-2 g full scale)
        self.write_reg(CTRL1_XL, 0x80)?;

        // Gyro
        // 0x80 = 0b10000000
        // ODR = 1000 (1.66 kHz (high performance)); FS_G = 00 (245 dps DS33, 250 dps DSO)
        self.write_reg(CTRL2_G, 0x80)?;

        // Common
        // 0x04 = 0b00000100
        // IF_INC = 1 (automatically increment register address)
        self.write_reg(CTRL3_C, 0x04)?;

        Ok(())
    }

    /// Writes `value` to the sensor register `reg` (see [`registers`]).
    pub fn write_reg(&mut self, reg: u8, value: u8) -> Result<()> {
        self.check_init()?;
        self.bus.write(&[reg, value])?;
        Ok(())
    }

    /// Reads and returns the sensor register `reg` (see [`registers`]).
    pub fn read_reg(&mut self, reg: u8) -> Result<u8> {
        self.check_init()?;
        let mut buf = [0u8; 1];
        self.bus.write_read(&[reg], &mut buf)?;
        Ok(buf[0])
    }

    /// Reads the 3 accelerometer channels, stores them in [`a`](Self::a) and returns them.
    ///
    /// Relies on register auto-increment (`IF_INC` in `CTRL3_C`, enabled by default).
    pub fn read_acc(&mut self) -> Result<Vector<i16>> {
        self.a = self.read_vector(OUTX_L_XL)?;
        Ok(self.a)
    }

    /// Reads the 3 gyro channels, stores them in [`g`](Self::g) and returns them.
    ///
    /// Relies on register auto-increment (`IF_INC` in `CTRL3_C`, enabled by default).
    pub fn read_gyro(&mut self) -> Result<Vector<i16>> {
        self.g = self.read_vector(OUTX_L_G)?;
        Ok(self.g)
    }

    /// Reads both the accelerometer and the gyro into [`a`](Self::a) and [`g`](Self::g).
    pub fn read(&mut self) -> Result<()> {
        self.read_acc()?;
        self.read_gyro()?;
        Ok(())
    }

    // Private methods /////////////////////////////////////////////////////

    fn check_init(&self) -> Result<()> {
        self.address.map(|_| ()).ok_or(Error::NotInitialized)
    }

    /// Reads 6 consecutive bytes starting at `start` as three little-endian i16.
    fn read_vector(&mut self, start: u8) -> Result<Vector<i16>> {
        self.check_init()?;
        let mut b = [0u8; 6];
        self.bus.write_read(&[start], &mut b)?;
        Ok(Vector::new(
            i16::from_le_bytes([b[0], b[1]]),
            i16::from_le_bytes([b[2], b[3]]),
            i16::from_le_bytes([b[4], b[5]]),
        ))
    }

    /// Reads `reg` at `address`, returning `None` on any bus error.
    /// Leaves the bus addressed to `address`; `init` sets the final address.
    fn test_reg(&mut self, address: u16, reg: u8) -> Option<u8> {
        self.bus.set_slave_address(address).ok()?;
        let mut buf = [0u8; 1];
        self.bus.write_read(&[reg], &mut buf).ok()?;
        Some(buf[0])
    }
}
