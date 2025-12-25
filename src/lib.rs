#![no_std]

#[cfg(feature = "SR74HC165N")]
mod sr74hc165n;
#[cfg(feature = "SR74HC165N")]
#[allow(unused)]
pub use sr74hc165n::SR74HC165N;

/// Hardware abstraction for different 8-bit parallel-in 8-bit serial-out shift registers. Currently only handles the 74HC165N (that's the only one I personally own)
pub mod shift_register {

    use cortex_m::delay::Delay;

    /// Represents shift registers that need a clock pulse in order to read the next parallel input pin
    pub trait ClockedShiftRegister {
        /// reads the serial pin from the shift register and returns the result
        fn read(&mut self, delay: &mut Delay) -> u8;
        /// retrieves the bit state from the last-read value at position `index`
        ///
        /// # Parameters:
        /// - `index` the index of the bit to access, from 0 (least significant) to 7 (most significant)
        ///
        /// # Panics:
        /// will panic if index > 7
        fn bit(&self, index: usize) -> u8;
    }
}
