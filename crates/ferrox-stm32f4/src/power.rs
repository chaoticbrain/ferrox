use core::marker::PhantomData;
use ferrox_core::hal::PowerDriver;

use crate::descriptor::{PocketHal, Qx7HalDescriptor};

pub struct Stm32f4PowerDriver<H: Qx7HalDescriptor = PocketHal> {
    _phantom: PhantomData<H>,
}

impl<H: Qx7HalDescriptor> Stm32f4PowerDriver<H> {
    pub const fn new() -> Self {
        Self {
            _phantom: PhantomData,
        }
    }
}

impl<H: Qx7HalDescriptor> Default for Stm32f4PowerDriver<H> {
    fn default() -> Self {
        Self::new()
    }
}

impl<H: Qx7HalDescriptor> PowerDriver for Stm32f4PowerDriver<H> {
    fn init(&mut self) {
        // Latch power ON immediately (PD0 on Q X7/Pocket/Zorro, PD1 on GX12)
        H::PWR_ON_PIN.enable_clock_and_output(true);

        // Configure power switch input with pull-up (PD1 on Q X7/Pocket/Zorro, PD0 on GX12)
        H::PWR_SWITCH_PIN.enable_clock_and_input_pullup();

        // Configure Status LED and turn it on to indicate power-on
        if let Some(led) = H::LED_STATUS {
            led.enable_clock_and_output(true);
        }
    }

    fn latch_on(&mut self) {
        H::PWR_ON_PIN.enable_clock_and_output(true);
    }

    fn latch_off(&mut self) {
        // Turn off status LED and RF module power rails
        if let Some(led) = H::LED_STATUS {
            led.set_low();
        }
        H::INT_RF_PWR.set_low();
        H::EXT_RF_PWR.set_low();

        // Wait for the user to release the power button and require 150 ms of continuous
        // released state (tactile switch debounce) before dropping PWR_ON. Backlight/LED/RF
        // are already off so the user knows to let go; debouncing prevents a release bounce
        // during rail decay from triggering a brownout reset into the bootloader.
        let mut released_ms = 0u16;
        while released_ms < 150 {
            crate::watchdog::feed();
            if H::PWR_SWITCH_PIN.is_low() {
                released_ms = 0;
            } else {
                released_ms = released_ms.saturating_add(10);
            }
            cortex_m::asm::delay(crate::chip::CYCLES_PER_MS * 10);
        }

        // Stop SysTick and mask all interrupts before collapsing VDD (matches EdgeTX boardOff())
        unsafe {
            let syst = &*cortex_m::peripheral::SYST::PTR;
            syst.csr.write(0);
        }
        cortex_m::interrupt::disable();

        // Release soft-power latch (PA6 on X9 Lite/S, PD0 on Q X7/Pocket/Zorro/T-Lite)
        H::PWR_ON_PIN.set_low();

        // Continuously feed IWDG while bulk caps drain so IWDG cannot reset into the bootloader
        loop {
            crate::watchdog::feed();
            cortex_m::asm::delay(crate::chip::CYCLES_PER_MS * 20);
        }
    }

    fn is_power_key_pressed(&mut self) -> bool {
        // Power switch is active LOW
        H::PWR_SWITCH_PIN.is_low()
    }

    fn set_leds(&mut self, on: bool) {
        if let Some(led) = H::LED_STATUS {
            if on {
                led.set_high();
            } else {
                led.set_low();
            }
        }
    }
}
