enum ConditionalFlags {
    FL_POS = 1 << 0, /* P */
    FL_ZRO = 1 << 1, /* Z */
    FL_NEG = 1 << 2, /* N */
}

impl Into<u16> for ConditionalFlags {
    fn into(self) -> u16 {
        self as u16
    }
}

struct Registers {
    R_R0: u16,
    R_R1: u16,
    R_R2: u16,
    R_R3: u16,
    R_R4: u16,
    R_R5: u16,
    R_R6: u16,
    R_R7: u16,
    R_PC: u16,
    R_COND: ConditionalFlags,
}

const PC_START: u16 = 0x3000;

impl Registers {
    fn new() -> Self {
        Self {
            R_R0: 0,
            R_R1: 0,
            R_R2: 0,
            R_R3: 0,
            R_R4: 0,
            R_R5: 0,
            R_R6: 0,
            R_R7: 0,
            R_PC: PC_START,
            R_COND: ConditionalFlags::FL_ZRO,
        }
    }
}

enum Opcodes {
    OP_BR = 0, /* branch */
    OP_ADD,    /* add  */
    OP_LD,     /* load */
    OP_ST,     /* store */
    OP_JSR,    /* jump register */
    OP_AND,    /* bitwise and */
    OP_LDR,    /* load register */
    OP_STR,    /* store register */
    OP_RTI,    /* unused */
    OP_NOT,    /* bitwise not */
    OP_LDI,    /* load indirect */
    OP_STI,    /* store indirect */
    OP_JMP,    /* jump */
    OP_RES,    /* reserved (unused) */
    OP_LEA,    /* load effective address */
    OP_TRAP,   /* execute trap */
}

const MEMORY_MAX: usize = 1 << 16;

fn main() {
    let mut memory: [u16; MEMORY_MAX] = [0; MEMORY_MAX];
    let mut registers = Registers::new();

    while (true) {
        match 1 {
            _ => {
                break;
            }
        }
    }
}
