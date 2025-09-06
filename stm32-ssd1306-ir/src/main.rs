#![deny(unsafe_code)]

#![no_main]
#![no_std]

use rtfm::app;

use stm32f1xx_hal::{
	prelude::*,
	gpio::{Input, Floating},
	serial::{Serial, Tx, Rx},
	timer::{Event, Timer}
};
use stm32f1xx_hal::i2c::{BlockingI2c, DutyCycle, Mode, Error};
use embedded_hal::blocking::i2c::Write;

use embedded_graphics::fonts::{Font6x8};
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;

use ssd1306::prelude::*;
use ssd1306::Builder;
use ssd1306::interface::DisplayInterface;

#[allow(unused_imports)]
use infrared::{
	InfraredReceiver,
	nec::*,
	rc5::*,
	remotes::{
		rc5::*
	},
};

const TIMER_FREQ: u32 = 40_000;

type IR_RECEIVER = InfraredReceiver<PB10<Input<Floating>>, Rc5>;
type DISP = GraphicsMode<Write<Error = Error>>;

#[app(device = stm32f1xx_hal::stm32)]
const APP: () = {
	//static mut IR_RECEIVER: LED = ();
	//static mut DISP: DISP = ();

	#[init]
	fn init(context: init::Context) -> init::LateResources {
		let device: stm32f1xx_hal::stm32::Peripherals = device;
		let mut flash = device.FLASH.constrain();
		let mut rcc = device.RCC.constrain();
		let mut afio = device.AFIO.constrain(&mut rcc.apb2);

		let clocks = rcc
			.cfgr
			.use_hse(8.mhz())
			.sysclk(48.mhz())
			.pclk1(24.mhz())
			.freeze(&mut flash.acr);

		let mut gpioa = device.GPIOA.split(&mut rcc.apb2);

		let mut gpiob = device.GPIOB.split(&mut rcc.apb2);

		let scl = gpiob.pb8.into_alternate_open_drain(&mut gpiob.crh);
		let sda = gpiob.pb9.into_alternate_open_drain(&mut gpiob.crh);

		let i2c = BlockingI2c::i2c1(
			device.I2C1,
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

		let mut disp: DISP = Builder::new().connect_i2c(i2c).into();

		let pin = gpiob.pb10.into_floating_input(&mut gpiob.crh);

		let mut timer = Timer::tim2(device.TIM2, &clocks, &mut rcc.apb1)
			.start_count_down(TIMER_FREQ.hz());

		timer.listen(Event::Update);

		disp.init().unwrap();

		let ir_receiver = InfraredReceiver::new(pin, TIMER_FREQ);

		init::LateResources {
			IR_RECEIVER: ir_receiver,
			DISP: disp
		}
	}

	#[interrupt(priority = 2, resources=[IR_RECEIVER, DISP])]
	fn TIM2() {
		static mut SAMPLECOUNTER: u32 = 0;

		let receiver = unsafe { RECEIVER.as_mut().unwrap() };

		if let Ok(Some(cmd)) = unsafe { receiver.sample(*SAMPLECOUNTER) } {
			let _ = resources.DISP.draw(
				Font6x8::render_str("Cmd") // ("Cmd: {} {}", cmd.address(), cmd.command())")
					.stroke(Some(BinaryColor::On))
					.translate(Point::new(0, 16))
					.into_iter()
			);
			resources.DISP.flush().unwrap();
		}

		unsafe { *SAMPLECOUNTER = SAMPLECOUNTER.wrapping_add(1); }
	}
};