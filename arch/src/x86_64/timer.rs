const PIT_CMD: u16 = 0x43;
const PIT_CH0: u16 = 0x40;
const PIT_FREQ: u32 = 1193182;

pub fn init(hz: u32) {
    let divisor = (PIT_FREQ / hz) as u16;
    super::outb(PIT_CMD, 0x36);
    super::outb(PIT_CH0, divisor as u8);
    super::outb(PIT_CH0, (divisor >> 8) as u8);
}
