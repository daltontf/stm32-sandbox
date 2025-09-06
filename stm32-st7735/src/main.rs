#![no_std]
#![no_main]

extern crate cortex_m;
extern crate cortex_m_rt as rt;
extern crate panic_semihosting;
extern crate stm32f1xx_hal as hal;

use cortex_m_rt::ExceptionFrame;
use cortex_m_rt::{entry, exception};
use embedded_graphics::image::{Image, ImageRaw, ImageRawLE};
use embedded_graphics::pixelcolor::{Rgb565, Rgb888};
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::circle::Circle;
use embedded_graphics::primitives::rectangle::Rectangle;
use embedded_graphics::style::PrimitiveStyle;

use hal::delay::Delay;
use hal::prelude::*;
use hal::spi::{Mode, Phase, Polarity, Spi};
use hal::stm32;
use st7735_lcd;
use st7735_lcd::Orientation;

const SIZEX: usize = 150;
const SIZEY: usize = 80;

struct LifeEngine {
    memory: [[[[u8; SIZEX / 8 + 1]; SIZEY]; 3]; 2],
}

const BLUE_MASK: u16 = 0b11111_000000_00000;
const GREEN_MASK: u16 = 0b00000_111111_00000;
const RED_MASK: u16 = 0b00000_000000_11111;

const BIT_PLANE_RGB: [u16; 3] = [RED_MASK, GREEN_MASK, BLUE_MASK];

impl LifeEngine {
    fn new() -> LifeEngine {
        LifeEngine {
            memory: [[[[0x00; SIZEX / 8 + 1]; SIZEY]; 3]; 2],
        }
    }

    fn other_buffer(buffer: usize) -> usize {
        (buffer + 1) % 2
    }

    fn cell_life_cycle(
        &mut self,
        buffer: usize,
        other_buffer: usize,
        bit_plane: usize,
        x: usize,
        y: usize,
    ) {
        let neighbor_count = self.count_neighbors(buffer, bit_plane, x, y);
        match neighbor_count {
            2 if self.is_alive(buffer, bit_plane, x, y) => {
                self.set_cell(other_buffer, bit_plane, x, y)
            }
            3 => self.set_cell(other_buffer, bit_plane, x, y),
            _ => self.clear_cell(other_buffer, bit_plane, x, y),
        }
    }

    fn life_cycle(&mut self, buffer: usize, bit_plane: usize) {
        let other_buffer = LifeEngine::other_buffer(buffer);
        for y in 0..SIZEY {
            for x in 0..SIZEX {
                self.cell_life_cycle(buffer, other_buffer, bit_plane, x, y);
            }
        }
    }

    fn set_cell(&mut self, buffer: usize, bit_plane: usize, x: usize, y: usize) {
        self.memory[buffer][bit_plane][y][x / 8] |= 128 >> (x as u8 % 8)
    }

    fn clear_cell(&mut self, buffer: usize, bit_plane: usize, x: usize, y: usize) {
        self.memory[buffer][bit_plane][y][x / 8] &= !(128 >> (x as u8 % 8))
    }

    fn is_alive(&self, buffer: usize, bit_plane: usize, x: usize, y: usize) -> bool {
        self.memory[buffer][bit_plane][y][x / 8] & 128 >> (x % 8) as u8 > 0
    }

    fn count_neighbors(&mut self, buffer: usize, bit_plane: usize, x: usize, y: usize) -> u8 {
        let mut rc: u8 = 0;

        //        let x_left =  x - 1; //if x > 0 { x - 1 } else { SIZEX / 4 - 1 };
        //        let x_right = x + 1; // if x < SIZEX / 4 - 1 { x + 1 } else { 0 };
        //        let y_above = y - 1; //if y > 0 { y - 1 } else { SIZEY - 1 };
        //        let y_below = y + 1; //if y < SIZEY - 1 { y + 1 } else { 0 };

        if y > 0 {
            if x > 0 && self.is_alive(buffer, bit_plane, x - 1, y - 1) {
                rc += 1
            }
            if self.is_alive(buffer, bit_plane, x, y - 1) {
                rc += 1
            }
            if x < SIZEX - 1 && self.is_alive(buffer, bit_plane, x + 1, y - 1) {
                rc += 1
            }
        }

        if x > 0 && self.is_alive(buffer, bit_plane, x - 1, y) {
            rc += 1
        }
        if x < SIZEX - 1 && self.is_alive(buffer, bit_plane, x + 1, y) {
            rc += 1
        }

        if y < SIZEY - 1 {
            if x > 0 && self.is_alive(buffer, bit_plane, x - 1, y + 1) {
                rc += 1
            }
            if self.is_alive(buffer, bit_plane, x, y + 1) {
                rc += 1
            }
            if x < SIZEX - 1 && x < SIZEX - 1 && self.is_alive(buffer, bit_plane, x + 1, y + 1) {
                rc += 1
            }
        }

        rc
    }

    fn write_pixels_for_row(&self, buffer: usize, y: usize, row_data: &mut [u16]) {
        for x in 0..SIZEX {
            row_data[x] = 0x0000;
            for bit_plane in 0..3 as usize {
                if self.is_alive(buffer, bit_plane, x, y) {
                    row_data[x] |= BIT_PLANE_RGB[bit_plane];
                }
            }
        }
    }

    fn make_right_glider(&mut self, buffer: usize, bit_plane: usize, x: usize, y: usize) {
        self.set_cell(buffer, bit_plane, x + 1, y);
        self.set_cell(buffer, bit_plane, x + 2, y + 1);
        self.set_cell(buffer, bit_plane, x, y + 2);
        self.set_cell(buffer, bit_plane, x + 1, y + 2);
        self.set_cell(buffer, bit_plane, x + 2, y + 2);
    }
}

#[entry]
fn main() -> ! {
    let cp = cortex_m::Peripherals::take().unwrap();
    let dp = stm32::Peripherals::take().unwrap();

    let mut flash = dp.FLASH.constrain();
    let mut rcc = dp.RCC.constrain();

    let clocks = rcc
        .cfgr
        .use_hse(8.mhz())
        .sysclk(72.mhz())
        .pclk1(36.mhz())
        .freeze(&mut flash.acr);

    let mut afio = dp.AFIO.constrain(&mut rcc.apb2);

    let mut gpioa = dp.GPIOA.split(&mut rcc.apb2);
    let mut gpiob = dp.GPIOB.split(&mut rcc.apb2);
    let mut gpioc = dp.GPIOC.split(&mut rcc.apb2);

    let mut lcd = st7735_lcd::ST7735::new(
        Spi::spi1(
            dp.SPI1,
            (
                gpioa.pa5.into_alternate_push_pull(&mut gpioa.crl),
                gpioa.pa6.into_floating_input(&mut gpioa.crl),
                gpioa.pa7.into_alternate_push_pull(&mut gpioa.crl),
            ),
            &mut afio.mapr,
            Mode {
                polarity: Polarity::IdleLow,
                phase: Phase::CaptureOnFirstTransition,
            },
            16.mhz(),
            clocks,
            &mut rcc.apb2,
        ),
        gpiob.pb0.into_push_pull_output(&mut gpiob.crl),
        gpiob.pb1.into_push_pull_output(&mut gpiob.crl),
        true,
        false,
        160,
        128,
    );

    let mut delay = Delay::new(cp.SYST, clocks);

    lcd.init(&mut delay).unwrap();

    lcd.set_orientation(&Orientation::Landscape).unwrap();

    let mut led = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);

    // lcd.draw(
    //     Rectangle::new(Coord::new(0, 0), Coord::new(160, 128)).fill(Some(Rgb565::from((16, 16, 16)))),
    // );

    // for i in 0u8..60 {
    //     lcd.draw(
    //         Circle::new(Coord::new(80, 64), 60 - i as u32)
    //             .fill(Some(Rgb565::from((i * 4, i * 4, i * 4)))),
    //     );
    // }

    let mut life_engine = LifeEngine::new();

    let mut row_data = [0u16; SIZEX];

    Rectangle::new(Point::new(0, 0), Point::new(160, 128))
        .into_styled(PrimitiveStyle::with_fill(Rgb565::WHITE))
        .draw(&mut lcd)
        .unwrap();

    lcd.set_offset(5, 24);

    let mut buffer: usize = 0;

    // for x in 0..50 {
    //     for y in 0..50 {
    //         life_engine.set_cell(buffer, 0, x + 50, y + 5);
    //         life_engine.set_cell(buffer, 1, x + 50, y + 15);
    //         life_engine.set_cell(buffer, 2, x + 50, y + 25);
    //     }
    // }

    for x in 0..30 {
        life_engine.make_right_glider(buffer, 0, x * 5, 0);

        life_engine.make_right_glider(buffer, 1, x * 5, 5);

        life_engine.make_right_glider(buffer, 2, x * 5, 10);

        life_engine.make_right_glider(buffer, 0, x * 5, 15);
        life_engine.make_right_glider(buffer, 1, x * 5, 15);

        life_engine.make_right_glider(buffer, 0, x * 5, 20);
        life_engine.make_right_glider(buffer, 2, x * 5, 20);

        life_engine.make_right_glider(buffer, 1, x * 5, 25);
        life_engine.make_right_glider(buffer, 2, x * 5, 25);

        life_engine.make_right_glider(buffer, 0, x * 5, 30);
        life_engine.make_right_glider(buffer, 1, x * 5, 30);
        life_engine.make_right_glider(buffer, 2, x * 5, 30);
    }

    loop {
        for y in 0..SIZEY {
            life_engine.write_pixels_for_row(buffer, y, &mut row_data);
            let row_bytes = unsafe {
                ::core::slice::from_raw_parts(row_data.as_ptr() as *const u8, row_data.len() * 2)
            };
            let img: ImageRawLE<Rgb565> = ImageRaw::new(row_bytes, SIZEX as u32, 1);
            Image::new(&img, Point::new(0, y as i32))
                .draw(&mut lcd)
                .unwrap();
        }

        life_engine.life_cycle(buffer, 0);
        life_engine.life_cycle(buffer, 1);
        life_engine.life_cycle(buffer, 2);

        buffer = LifeEngine::other_buffer(buffer);
    }
}

#[exception]
fn HardFault(ef: &ExceptionFrame) -> ! {
    panic!("{:#?}", ef);
}
