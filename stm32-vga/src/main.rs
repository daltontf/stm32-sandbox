// std and main are not available for bare metal software
#![no_std]
#![no_main]

extern crate panic_halt;

//use cortex_m_semihosting::{hprintln};

use nb::block;

use stm32f1xx_hal::{pac, prelude::*, serial::Serial};

use cortex_m_rt::entry;

const VID_HSIZE: usize = 50; // Horizontal resolution (in bytes)
const VID_VSIZE: usize = 200; // Vertical resolution (in lines)
const VTOTAL: u16 = 52;

static fb: [[u8; VID_VSIZE]; VID_HSIZE + 2] = [[0u8; VID_VSIZE]; VID_HSIZE + 2];

// use `main` as the entry point of this application
#[entry]
fn main() -> ! {
    let peripherals = pac::Peripherals::take().unwrap();

    // Take ownership over the raw flash and rcc devices and convert them
    // into the corresponding HAL structs
    let mut flash = peripherals.FLASH.constrain();

    peripherals.RCC.ahbenr.write(|w| w.dma1en().enabled());
    peripherals.RCC.apb1enr.write(|w| w.tim2en().enabled());
    peripherals.RCC.apb2enr.write(|w| {
        w.adc1en().enabled();
        w.spi1en().enabled();
        w.tim1en().enabled();
        w.afioen().enabled()
    });

    peripherals.GPIOA.crl.write(|w| {
        w.cnf7().alt_push_pull();
        w.mode7().output2()
    });

    peripherals.DMA1.ch3.cr.write(|w| {
        w.dir().from_peripheral();
        w.circ().disabled();
        w.pinc().disabled();
        w.minc().enabled();
        w.psize().bits8();
        w.msize().bits8();
        w.pl().low();
        w.mem2mem().disabled()
    });
    peripherals.DMA1.ch3.ndtr.write(|w| w.ndt().bits(VTOTAL));

    let par = &peripherals.SPI1.dr as *const _ as u32;

    peripherals.DMA1.ch3.par.write(|w| w.pa().bits(park));
    peripherals
        .DMA1
        .ch3
        .mar
        .write(|w| w.ma().bits(&fb as *const _ as u32));

    peripherals.SPI1.cr1.write(|w| {
        w.bidimode().set_bit();
        w.bidioe().set_bit();
        w.dff().eight_bit();
        w.rxonly().clear_bit();
        w.mstr().master();
        w.cpol().idle_low();
        w.cpha().second_edge();
        w.br().div4();
        w.lsbfirst().msbfirst();
        w.ssm().set_bit()
    });

    peripherals.SPI1.i2scfgr.write(|w| w.i2smod().spimode());
    peripherals.SPI1.crcpr.write(|w| w.crcpoly().bits(7));
    peripherals.SPI1.cr1.write(|w| w.crcen().enabled());
    peripherals.SPI1.cr2.write(|w| w.txdmaen().enabled());

    let core = pac::CorePeripherals::take().unwrap();

    //core.NVIC.iser.

    //peripherals.NVIC_STIR.stir.write(|w| w.)

    /*
    nvic.NVIC_IRQChannel = DMA1_Channel3_IRQn;
    nvic.NVIC_IRQChannelPreemptionPriority = 0;
    nvic.NVIC_IRQChannelSubPriority = 0;
    nvic.NVIC_IRQChannelCmd = ENABLE;
    NVIC_Init(&nvic);

    tmppriority = (0x700 - ((SCB->AIRCR) & (uint32_t)0x700))>> 0x08;
    tmppre = (0x4 - tmppriority);
    tmpsub = tmpsub >> tmppriority;

    tmppriority = (uint32_t)NVIC_InitStruct->NVIC_IRQChannelPreemptionPriority << tmppre;
    tmppriority |=  NVIC_InitStruct->NVIC_IRQChannelSubPriority & tmpsub;
    tmppriority = tmppriority << 0x04;

    NVIC->IP[NVIC_InitStruct->NVIC_IRQChannel] = tmppriority;

    /* Enable the Selected IRQ Channels --------------------------------------*/
    NVIC->ISER[NVIC_InitStruct->NVIC_IRQChannel >> 0x05] =
      (uint32_t)0x01 << (NVIC_InitStruct->NVIC_IRQChannel & (uint8_t)0x1F);

    */

    let mut rcc = peripherals.RCC.constrain();

    loop {}
}
