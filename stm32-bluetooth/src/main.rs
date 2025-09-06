#![no_std]
#![no_main]

extern crate panic_halt;

//use cortex_m_semihosting::{hprintln};

use nb::block;

use stm32f1xx_hal::{
    i2c::{BlockingI2c, DutyCycle, Mode},
    pac,
    prelude::*,
    serial::Serial,
};

use ssd1306::{prelude::*, Builder};

use cortex_m_rt::entry;

#[entry]
fn main() -> ! {
    // Get access to the device specific peripherals from the peripheral access crate
    let peripherals = pac::Peripherals::take().unwrap();

    // Take ownership over the raw flash and rcc devices and convert them
    // into the corresponding HAL structs
    let mut flash = peripherals.FLASH.constrain();
    let mut rcc = peripherals.RCC.constrain();

    // Freeze the configuration of all the clocks in the system and store
    // the frozen frequencies in `clocks`
    let clocks = rcc.cfgr.freeze(&mut flash.acr);

    // Prepare the GPIOB peripheral
    let mut gpioa = peripherals.GPIOA.split(&mut rcc.apb2);

    let mut afio = peripherals.AFIO.constrain(&mut rcc.apb2);

    let serial = Serial::usart2(
        peripherals.USART2,
        (
            gpioa.pa2.into_alternate_push_pull(&mut gpioa.crl),
            gpioa.pa3,
        ),
        &mut afio.mapr,
        38400.bps(),
        clocks,
        &mut rcc.apb1,
    );
    // Split the serial struct into a receiving and a transmitting part
    let (mut tx, mut rx) = serial.split();

    // Acquire the GPIOC peripheral
    let mut gpioc = peripherals.GPIOC.split(&mut rcc.apb2);

    // Configure gpio C pin 14 as a push-pull output. The `crh` register is
    // passed to the function in order to configure the port. For pins 0-7,
    // crl should be passed instead.
    let mut led = gpioc.pc14.into_push_pull_output(&mut gpioc.crh);

    led.set_high();

    let mut gpiob = peripherals.GPIOB.split(&mut rcc.apb2);

    let scl = gpiob.pb8.into_alternate_open_drain(&mut gpiob.crh);
    let sda = gpiob.pb9.into_alternate_open_drain(&mut gpiob.crh);

    let i2c = BlockingI2c::i2c1(
        peripherals.I2C1,
        (scl, sda),
        &mut afio.mapr,
        Mode::Fast {
            frequency: 400_000,
            duty_cycle: DutyCycle::Ratio2to1,
        },
        clocks,
        &mut rcc.apb1,
        1000,
        10,
        1000,
        1000,
    );

    let mut disp: TerminalMode<_> = Builder::new().connect_i2c(i2c).into();
    disp.init().unwrap();
    let _ = disp.clear();

    disp.print_char('>');

    // Wait for input from serial (connected to HC-05) to change the state of the LED
    loop {
        let input = block!(rx.read()).unwrap() as char;
        // hprintln!("ack").unwrap();
        if input == '1' {
            led.set_high();
            tx.write('H' as u8).unwrap();
        } else if input == '0' {
            led.set_low();
            tx.write('L' as u8).unwrap();
        } else {
            tx.write('?' as u8).unwrap();
        }
        disp.print_char(input);
    }
}
