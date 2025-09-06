#![deny(unsafe_code)]
#![no_main]
#![no_std]

extern crate panic_semihosting;

use rtfm::{app, Instant};
use stm32f1xx_hal::gpio::{gpioc, Output, PushPull};
use stm32f1xx_hal::prelude::*;

const PERIOD: u32 = 1_000_000;

type LED = gpioc::PC14<Output<PushPull>>;

#[app(device = stm32f1xx_hal::stm32)]
const APP: () = {
    static mut LED: LED = ();

    #[init(schedule = [foo])]
    fn init() -> init::LateResources {
        schedule.foo(Instant::now() + PERIOD.cycles()).unwrap();
        let device: stm32f1xx_hal::stm32::Peripherals = device;
        let mut flash = device.FLASH.constrain();
        let mut rcc = device.RCC.constrain();
        let mut _afio = device.AFIO.constrain(&mut rcc.apb2);
        let _clocks = rcc.cfgr.freeze(&mut flash.acr);
        let mut gpioc = device.GPIOC.split(&mut rcc.apb2);
        let mut led = gpioc.pc14.into_push_pull_output(&mut gpioc.crh);

        led.set_high();

        init::LateResources { LED: led }
    }

    #[task(schedule = [foo], resources = [LED])]
    fn foo() {
        if resources.LED.is_set_high() {
            resources.LED.set_low();
        } else {
            resources.LED.set_high();
        }

        schedule.foo(scheduled + PERIOD.cycles()).unwrap();
    }

    extern "C" {
        fn USART1();
    }
};
