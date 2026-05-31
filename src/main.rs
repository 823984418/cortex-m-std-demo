#![no_main]

const _: () = {
    #[allow(unused_imports)]
    use cortex_m;
    #[allow(unused_imports)]
    use cortex_m_rt;
    #[allow(unused_imports)]
    use cortex_m_std_dummy;
};

use std::ffi::{c_int, c_void};
use std::mem::MaybeUninit;

use cortex_m_rt::entry;
use libc::{size_t, ssize_t};

/// cortex_m_std_dummy delegates the system allocator directly to the global allocator,
/// so the user must specify their own global allocator
fn allocator_init() {
    const HEAP_SIZE: usize = 4 * 1024;

    #[global_allocator]
    static ALLOCATOR: embedded_alloc::LlffHeap = embedded_alloc::LlffHeap::empty();

    static mut HEAP: MaybeUninit<[u8; HEAP_SIZE]> = MaybeUninit::uninit();

    #[allow(static_mut_refs)]
    unsafe {
        ALLOCATOR.init(HEAP.as_mut_ptr().addr(), HEAP_SIZE);
    }
}

#[unsafe(no_mangle)]
extern "C" fn write(fd: c_int, buf: *const c_void, count: size_t) -> ssize_t {
    match fd {
        libc::STDOUT_FILENO | libc::STDERR_FILENO => unsafe {
            let slice = std::slice::from_raw_parts(buf as *const u8, count);
            let string = str::from_utf8_unchecked(slice);
            rtt_target::rprint!(string);
            count as ssize_t
        },
        _ => 0,
    }
}

#[entry]
fn main() -> ! {
    rtt_target::rtt_init_print!();
    allocator_init();

    // Please note that Rust allocates up to 1KB of buffering for stdout,
    // so this example is for demonstration purposes only.
    // Avoid writing to standard output in actual use.
    println!("Hello, world!");

    loop {}
}
