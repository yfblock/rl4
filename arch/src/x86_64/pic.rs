const PIC1_CMD: u16 = 0x20;
const PIC1_DATA: u16 = 0x21;
const PIC2_CMD: u16 = 0xA0;
const PIC2_DATA: u16 = 0xA1;

fn io_wait() {
    super::outb(0x80, 0);
}

pub fn init() {
    // ICW1: cascade, ICW4 needed
    super::outb(PIC1_CMD, 0x11);
    io_wait();
    super::outb(PIC2_CMD, 0x11);
    io_wait();

    // ICW2: remap IRQ vectors
    super::outb(PIC1_DATA, 32); // IRQ 0-7  → 32-39
    io_wait();
    super::outb(PIC2_DATA, 40); // IRQ 8-15 → 40-47
    io_wait();

    // ICW3: cascade wiring
    super::outb(PIC1_DATA, 0x04);
    io_wait();
    super::outb(PIC2_DATA, 0x02);
    io_wait();

    // ICW4: 8086 mode
    super::outb(PIC1_DATA, 0x01);
    io_wait();
    super::outb(PIC2_DATA, 0x01);
    io_wait();

    // Mask all IRQs
    super::outb(PIC1_DATA, 0xFF);
    super::outb(PIC2_DATA, 0xFF);
}

pub fn send_eoi(irq: u8) {
    if irq >= 8 {
        super::outb(PIC2_CMD, 0x20);
    }
    super::outb(PIC1_CMD, 0x20);
}

pub fn set_mask(irq: u8, masked: bool) {
    let (port, bit) = if irq < 8 {
        (PIC1_DATA, irq)
    } else {
        (PIC2_DATA, irq - 8)
    };
    let val = super::inb(port);
    if masked {
        super::outb(port, val | (1 << bit));
    } else {
        super::outb(port, val & !(1 << bit));
    }
}
