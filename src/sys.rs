use core::arch::asm;

// linux x86_64 syscalls, NOT PORTABLE
const WRITE_SYSCALL_NUM: usize = 1;

#[allow(non_camel_case_types)]
type size_t = usize;
#[allow(non_camel_case_types)]
type ssize_t = isize;
#[allow(non_camel_case_types)]
type int = i32;

pub fn write(file_descriptor: int, buffer: &[u8]) -> ssize_t {
    let bytes_written: ssize_t;

    let buffer_pointer = buffer.as_ptr();
    let buffer_byte_length = buffer.len();

    unsafe {
        asm!(
            "syscall",
            inout("rax") WRITE_SYSCALL_NUM => bytes_written,
            in("rdi") file_descriptor,
            in("rsi") buffer_pointer,
            in("rdx") buffer_byte_length,

            out("rcx") _,
            out("r11") _,
            options(nostack)
        )
    }

    bytes_written
}
