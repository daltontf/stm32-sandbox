// std and main are not available for bare metal software
#![no_std]
#![no_main]

extern crate cortex_m_rt;
extern crate panic_halt;

use cortex_m_rt::entry;

use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{Circle, Rectangle, Triangle};
use stm32f1xx_hal::i2c::{BlockingI2c, DutyCycle, Mode};
use stm32f1xx_hal::prelude::*;
use stm32f1xx_hal::stm32;

use ssd1306::prelude::*;
use ssd1306::Builder;

const DATA: &[u8] = &[
    0b00000001, 0b10000000, 0b00000010, 0b01000000, 0b00000100, 0b00100000, 0b00001000, 0b00010000,
    0b00010000, 0b00001000, 0b00100000, 0b00000100, 0b01000000, 0b00000010, 0b11111111, 0b11111111,
];

const SIZEX: usize = 128;
const SIZEY: usize = 48;

struct LifeEngine {
    memory: [[[[u8; SIZEX / 4]; SIZEY]; 1]; 2],
}

impl LifeEngine {
    fn new() -> LifeEngine {
        LifeEngine {
            memory: [[[[0x00; SIZEX / 4]; SIZEY]; 1]; 2],
        }
    }

    fn other_buffer(buffer: usize) -> usize {
        (buffer + 1) % 2
    }

    fn cell_life_cycle(&mut self, buffer: usize, bit_plane: usize, x: usize, y: usize) {
        let neighbor_count = self.count_neighbors(buffer, bit_plane, x, y);
        let other_buffer = LifeEngine::other_buffer(buffer);
        match neighbor_count {
            2 if self.is_alive(buffer, bit_plane, x, y) => {
                self.set_cell(other_buffer, bit_plane, x, y)
            }
            3 => self.set_cell(other_buffer, bit_plane, x, y),
            _ => self.clear_cell(other_buffer, bit_plane, x, y),
        }
    }

    fn life_cycle(&mut self, buffer: usize, bit_plane: usize) {
        for y in 0..SIZEY {
            for x in 0..SIZEX {
                self.cell_life_cycle(buffer, bit_plane, x, y);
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
}

// use `main` as the entry point of this application
#[entry]
fn main() -> ! {
    let peripherals = stm32::Peripherals::take().unwrap();

    let mut flash = peripherals.FLASH.constrain();
    let mut rcc = peripherals.RCC.constrain();

    let clocks = rcc.cfgr.freeze(&mut flash.acr);

    let mut afio = peripherals.AFIO.constrain(&mut rcc.apb2);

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

    let mut disp: GraphicsMode<_> = Builder::new().connect_i2c(i2c).into();

    disp.init().unwrap();

    let mut life_engine = LifeEngine::new();

    //	let image: Image<BinaryColor> = Image::new(DATA, 16, 8);
    //
    //	disp.draw(&image);
    //	disp.draw(&image.translate(Point::new(16, 0)));
    //	disp.draw(&image.translate(Point::new(16, 16)));
    //	disp.draw(&image.translate(Point::new(0, 16)));
    //
    //	disp.draw(Circle::new(
    //		Point::new(64, 40), 23).stroke(Some(BinaryColor::On))
    //			.into_iter()
    //	);
    //
    //	disp.flush().unwrap();

    let mut buffer: usize = 0;

    for x in 0..90 {
        for y in 0..25 {
            life_engine.set_cell(buffer, 0, x + 20, y + 20);
        }
    }

    loop {
        for y in 16..SIZEY {
            for x in 0..SIZEX {
                disp.set_pixel(
                    x as u32,
                    y as u32,
                    if life_engine.is_alive(buffer, 0, x, y) {
                        1
                    } else {
                        0
                    },
                );
            }
        }

        life_engine.life_cycle(buffer, 0);

        buffer = LifeEngine::other_buffer(buffer);

        disp.flush().unwrap();
    }
}
