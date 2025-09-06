#![deny(unsafe_code)]
#![no_main]
#![no_std]

// use cortex_m_semihosting::hprintln;
use rtfm::app;

extern crate panic_semihosting;

use stm32f1xx_hal::i2c::{BlockingI2c, DutyCycle, Mode};
use stm32f1xx_hal::prelude::*;
use stm32f1xx_hal::{
    gpio,
    serial::{Config, Rx, Serial, Tx},
    stm32,
};

//use embedded_graphics::fonts::Font6x8;
//use embedded_graphics::fonts::font_builder::{FontBuilder};
//use embedded_graphics::pixelcolor::BinaryColor;
//kkuse embedded_graphics::prelude::*;

use embedded_hal::digital::v2::OutputPin;

use ssd1306::interface::I2cInterface;
use ssd1306::prelude::*;
use ssd1306::Builder;

type LED = gpio::gpioc::PC14<gpio::Output<gpio::PushPull>>;
type TX = Tx<stm32::USART2>;
type RX = Rx<stm32::USART2>;
type DISP = TerminalMode<
    I2cInterface<
        BlockingI2c<
            stm32f1xx_hal::stm32::I2C1,
            (
                gpio::gpiob::PB8<gpio::Alternate<gpio::OpenDrain>>,
                gpio::gpiob::PB9<gpio::Alternate<gpio::OpenDrain>>,
            ),
        >,
    >,
>;

//BlockingI2c<I2C1, (PB8<Alternate<OpenDrain>>, PB9<Alternate<OpenDrain>>)>

#[app(device = stm32f1xx_hal::pac, peripherals = true)]
const APP: () = {
    struct Resources {
        LED: LED,
        TX: TX,
        RX: RX,
        DISP: DISP,
    }

    #[init]
    fn init(ctx: init::Context) -> init::LateResources {
        let device: stm32f1xx_hal::stm32::Peripherals = ctx.device;
        let mut flash = device.FLASH.constrain();
        let mut rcc = device.RCC.constrain();
        let mut afio = device.AFIO.constrain(&mut rcc.apb2);
        let clocks = rcc.cfgr.freeze(&mut flash.acr);

        let mut gpioc = device.GPIOC.split(&mut rcc.apb2);
        let mut led = gpioc.pc14.into_push_pull_output(&mut gpioc.crh);

        led.set_high().unwrap();

        let mut gpioa = device.GPIOA.split(&mut rcc.apb2);

        let mut serial = Serial::usart2(
            device.USART2,
            (
                gpioa.pa2.into_alternate_push_pull(&mut gpioa.crl),
                gpioa.pa3,
            ),
            &mut afio.mapr,
            Config::default().baudrate(38400.bps()),
            clocks,
            &mut rcc.apb1,
        );

        serial.listen(stm32f1xx_hal::serial::Event::Rxne);

        // Split the serial struct into a receiving and a transmitting part
        let (tx, rx) = serial.split();

        let mut gpiob = device.GPIOB.split(&mut rcc.apb2);

        let scl = gpiob.pb8.into_alternate_open_drain(&mut gpiob.crh);
        let sda = gpiob.pb9.into_alternate_open_drain(&mut gpiob.crh);

        let i2c = BlockingI2c::i2c1(
            device.I2C1,
            (scl, sda),
            &mut afio.mapr,
            Mode::Fast {
                frequency: 400_000.hz(),
                duty_cycle: DutyCycle::Ratio2to1,
            },
            clocks,
            &mut rcc.apb1,
            1000,
            10,
            1000,
            1000,
        );

        let mut disp: DISP = Builder::new().connect_i2c(i2c).into();
        disp.init().unwrap();
        let _ = disp.clear();

        disp.print_char('>').unwrap();

        init::LateResources {
            LED: led,
            TX: tx,
            RX: rx,
            DISP: disp,
        }
    }

    #[task(binds = USART2, priority = 2, resources=[LED, TX, RX, DISP])]
    fn usart2(ctx: usart2::Context) {
        let input = ctx.resources.RX.read().unwrap() as char;
        if input == '1' {
            ctx.resources.LED.set_high().unwrap();
            ctx.resources.TX.write('H' as u8).unwrap();
        //ctx.resources.DISP.print_char('H').unwrap();
        } else if input == '0' {
            ctx.resources.LED.set_low().unwrap();
            ctx.resources.TX.write('L' as u8).unwrap();
        //ctx.resources.DISP.print_char('L').unwrap();
        } else {
            ctx.resources.TX.write('?' as u8).unwrap();
            //ctx.resources.DISP.print_char('?').unwrap();
        }
        ctx.resources.DISP.print_char(input).unwrap();

        ctx.resources.DISP.flush().unwrap();
    }
};
