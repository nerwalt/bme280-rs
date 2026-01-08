#![no_std]
#![no_main]

use defmt::*;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_nrf::gpio::{Level, Output, OutputDrive};
use embassy_nrf::twim::{self, Twim};
use embassy_nrf::{bind_interrupts, peripherals};
use embassy_time::{Delay, Timer};
use panic_probe as _;
use static_cell::ConstStaticCell;

bind_interrupts!(struct Irqs {
    TWISPI0 => twim::InterruptHandler<peripherals::TWISPI0>;
});

use bme280::i2c::AsyncBME280;

// NOTE: The sensor enable and I2C configuration below are for a specific dev board. The enable
// will likely not exist on other boards and the i2c configuration will also likely differ. Change
// or comment out as needed.

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_nrf::init(Default::default());

    info!("Enabling sensor");
    let _sensor_enable = Output::new(p.P1_03, Level::High, OutputDrive::Standard);
    Timer::after_millis(100).await;

    info!("Initializing I2C");
    let mut config = twim::Config::default();
    config.frequency = twim::Frequency::K400;
    config.sda_pullup = true;
    config.sda_high_drive = true;
    config.scl_pullup = true;
    config.scl_high_drive = true;
    let twi = p.TWISPI0;
    let sda = p.P0_26;
    let scl = p.P0_27;
    static RAM_BUFFER: ConstStaticCell<[u8; 16]> = ConstStaticCell::new([0; 16]);
    let i2c = Twim::new(twi, Irqs, sda, scl, config, RAM_BUFFER.take());

    info!("Initializing BME280 driver");
    let mut bme280 = AsyncBME280::new_primary(i2c);
    let mut delay = Delay;
    bme280.init(&mut delay).await.unwrap();

    const NUM_MEASUREMENTS: usize = 10;
    info!("Taking {} measurements", NUM_MEASUREMENTS);
    for n in 0..NUM_MEASUREMENTS {
        let measurements = bme280.measure(&mut delay).await.unwrap();
        info!("{}", n);
        info!(" Relative Humidity = {}%", measurements.humidity);
        info!(" Temperature = {} deg C", measurements.temperature);
        info!(" Pressure = {} pascals", measurements.pressure);

        Timer::after_millis(1000).await;
    }

    info!("Done!");
}
