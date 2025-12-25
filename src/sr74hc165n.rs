use cortex_m::delay::Delay;
use embedded_hal::digital::{InputPin, OutputPin};

use crate::shift_register::ClockedShiftRegister;

/// Driver for 74HC165N parallel-in serial-out shift register.
///
/// Data sheet (for the texas instruments version) is located at [The Texas Instruments Website](https://www.ti.com/lit/ds/symlink/sn74hc165.pdf?ts=1766631791631&ref_url=https%253A%252F%252Fwww.digikey.com%252Fen%252Fproducts%252Fdetail%252Ftexas-instruments%252FSN74HC165PWRG4%252F1570767)
///
/// When reading from the serial pin (Qh), pin H is treated as the most significant bit, with pin A being treated as the least significant
///
/// note: SR stands for "shift register" only for purposes of this library and is not the manufacturer code on the chip itself
pub struct SR74HC165N<IN, MODE, CLK>
where
    IN: InputPin,
    MODE: OutputPin,
    CLK: OutputPin,
{
    /// the line going _in_ to the micro controller
    serial_in: IN,
    /// The output pin that controls if the chip can output the byte on the [`serial_in`] line or if it's reading on the parallel pins
    mode: MODE,
    /// The clock line used to read bits from [`serial_in`]
    clock: CLK,
    /// used to cache the last read value in case the chip is disabled TODO
    pub last_read: u8,
}

impl<IN, MODE, CLK> SR74HC165N<IN, MODE, CLK>
where
    IN: InputPin,
    MODE: OutputPin,
    CLK: OutputPin,
{
    /// Creates a handle for the SR74HC165N connected to the passed pins
    pub fn new(serial_in: IN, mode: MODE, clock: CLK) -> Self {
        Self {
            serial_in,
            mode,
            clock,
            last_read: 0,
        }
    }
}

impl<IN, MODE, CLK> ClockedShiftRegister for SR74HC165N<IN, MODE, CLK>
where
    IN: InputPin,
    MODE: OutputPin,
    CLK: OutputPin,
{
    fn read(&mut self, delay: &mut Delay) -> u8 {
        // zero out our last read to prevent misreads
        self.last_read = 0;
        let mut byte = 0u8;

        let Self {
            serial_in,
            clock,
            mode,
            last_read,
        } = self;

        // turn off mode so that the inputs load in
        mode.set_low().expect("mode pin could not be set low!");
        delay.delay_us(1);

        // the chip should have read the inputs at this point, so change the mode to start outputting
        mode.set_high().expect("mode pin could not be set high!");
        delay.delay_us(1);

        // the first bit (pin H) is immediately available without clocking
        byte |= (serial_in.is_high().unwrap() as u8) << 7;

        // clock is needed for the rest of the pins (G..A)
        for shift_count in 0..=6 {
            clock.set_high().expect("Failed to set clock high!");
            delay.delay_us(1);
            clock.set_low().expect("Failed to set clock low!");
            delay.delay_us(1);
            let read = (serial_in.is_high().unwrap() as u8) << (6 - shift_count);
            byte |= read;
        }

        *last_read = byte;
        byte
    }

    fn bit(&self, index: usize) -> u8 {
        if index > 7 {
            panic!("Attempted to index at a value more than a byte!")
        }
        let mask = 1u8 >> index;
        let value = self.last_read & mask;
        value
    }
}

#[cfg(feature = "defmt")]
impl<IN, MODE, CLK> defmt::Format for SR74HC165N<IN, MODE, CLK>
where
    IN: InputPin,
    MODE: OutputPin,
    CLK: OutputPin,
{
    fn format(&self, fmt: defmt::Formatter) {
        let last_read = self.last_read;
        defmt::write!(fmt, "SR74HC165N (last read: {})", last_read);
    }
}
