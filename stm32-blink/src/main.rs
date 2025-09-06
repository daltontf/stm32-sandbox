// std and main are not available for bare metal software
#![no_std]
#![no_main]

extern crate stm32f1;
extern crate panic_halt;
extern crate cortex_m_rt;

use cortex_m_rt::entry;
use stm32f1::stm32f103;

// use `main` as the entry point of this application
#[entry]
fn main() -> ! {
    // get handles to the hardware
    let peripherals = stm32f103::Peripherals::take().unwrap();
    let gpioc = &peripherals.GPIOC;
    let rcc = &peripherals.RCC;

    // enable the GPIO clock for IO port C
    rcc.apb2enr.write(|w| w.iopcen().set_bit());
    gpioc.crh.write(|w| unsafe {
        w.mode14().bits(0b11);
        w.cnf14().bits(0b00)
    });

    loop{
		  gpioc.bsrr.write(|w| {
			  w.bs14().set_bit()
		  });       
		  cortex_m::asm::delay(1_000_000);
		  gpioc.bsrr.write(|w| {
			  w.br14().set_bit()
		  });	
		  cortex_m::asm::delay(1_000_000);	
    }
}
