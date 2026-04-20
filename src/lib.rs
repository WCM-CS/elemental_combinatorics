#![no_std]

use core::fmt::{self, Write};


pub mod constants;
pub mod syn_amp;
pub mod team;
pub mod arena;



// Individual character models colors
// Synergy of different elemetns and amplification for stacking elements






// pub fn crust_print(message: &[u8]) {
//     unsafe {
//         // fd 1 is stdout
//         write(STDOUT_FILENO, message.as_ptr() as *const libc::c_void, message.len());
//     }
// }



struct Buffer {
    data: [u8; 512], // Your fixed-size "screen" buffer
    pos: usize,
}

impl Write for Buffer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        let bytes = s.as_bytes();
        let len = bytes.len();
        if self.pos + len > self.data.len() { return Err(fmt::Error); }
        self.data[self.pos..self.pos + len].copy_from_slice(bytes);
        self.pos += len;
        Ok(())
    }
}