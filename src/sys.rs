use core::arch::asm;

// linux x86_64 syscalls, NOT PORTABLE
const WRITE_SYSCALL_NUM: usize = 1;
const EXIT_GROUP_SYSCALL_NUM: usize = 231;
const EPOLL_CREATE_SYSCALL_NUM: usize = 213;

pub fn write(file_descriptor: i32, buffer: &[u8]) -> isize {
    let bytes_written: isize;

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

pub fn exit_group(exit_status: i32) -> ! {
    unsafe {
        asm!(
            "syscall",
            in("rax") EXIT_GROUP_SYSCALL_NUM,
            in("rdi") exit_status,

            options(nostack, noreturn)
        )
    }
}

///
/// Epoll create, creates a new epoll(7) instance, returns a file descriptor referring to the new epoll instance
pub fn epoll_create() -> i32 {
    let size: i32 = 1; // unnecessary, historic. Must be non 0
    let file_descriptor: i32;

    unsafe {
        asm!(
            "syscall",
            inout("rax") EPOLL_CREATE_SYSCALL_NUM as i32 => file_descriptor,
            in("rdi") size,

            out("rcx") _,
            out("r11") _,
            options(nostack)
        )
    }

    file_descriptor
}
