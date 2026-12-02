use super::FlashStorage;
use boot_core::SYSCLK_HZ;
use stm32f4xx_hal::{
    gpio::{GpioExt, Input, Output, PA5, PC13, PushPull},
    pac::{self, USART2},
    prelude::*,
    rcc::{Config, RccExt},
    serial::{Config as SerialConfig, Serial},
};

pub struct Board {
    pub ld2: PA5<Output<PushPull>>, // active-high
    pub button: PC13<Input>,        // active-low
    pub uart: Serial<USART2, u8>,
    pub flash: pac::FLASH,
}

impl Board {
    pub fn init() -> Self {
        let dp = pac::Peripherals::take().unwrap();
        let mut cp = cortex_m::Peripherals::take().unwrap();

        // Clocks
        let mut rcc = dp.RCC.freeze(Config::hsi().sysclk(SYSCLK_HZ.Hz()));
        my_assert_eq!(rcc.clocks.sysclk().raw(), SYSCLK_HZ);

        // Time
        cp.DCB.enable_trace();
        cp.DWT.enable_cycle_counter();

        // GPIO
        let gpioa = dp.GPIOA.split(&mut rcc);
        let gpioc = dp.GPIOC.split(&mut rcc);

        // UART
        let tx = gpioa.pa2;
        let rx = gpioa.pa3;

        let uart = Serial::<USART2, u8>::new(
            dp.USART2,
            (tx, rx),
            SerialConfig::default().baudrate(115_200.bps()),
            &mut rcc,
        );

        Self {
            ld2: gpioa.pa5.into_push_pull_output(),
            button: gpioc.pc13.into_input(),
            uart: uart.unwrap(),
            flash: dp.FLASH,
        }
    }

    pub fn button_pressed(&mut self) -> bool {
        self.button.is_low()
    }
}
