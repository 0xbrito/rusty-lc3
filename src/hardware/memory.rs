const MEMORY_SIZE: usize = 1 << 16;

pub struct Memory {
    data: [u16; MEMORY_SIZE],
}

impl Memory {
    pub fn new() -> Self {
        Self {
            data: [0; MEMORY_SIZE],
        }
    }

    pub fn read(&self, loc: usize) -> &u16 {
        &self.data[loc]
    }

    pub fn write(&mut self, loc: usize, value: u16) {
        self.data[loc] = value;
    }
}
