use core::arch::asm;

// linux x86_64 syscalls, NOT PORTABLE
const WRITE_SYSCALL_NUM: usize = 1;
const EXIT_GROUP_SYSCALL_NUM: usize = 231;
const EPOLL_CREATE_SYSCALL_NUM: usize = 213;
const EPOLL_CTL_SYSCALL_NUM: usize = 233;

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
///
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

#[repr(C, packed)]
pub struct EpollEvent {
    events: u32,
    data: u64,
}

enum EpollCtlAction {
    Add,
    Delete,
    Mod,
}

impl EpollCtlAction {
    fn to_int_repr(self) -> i32 {
        match self {
            EpollCtlAction::Add => 1,
            EpollCtlAction::Delete => 2,
            EpollCtlAction::Mod => 3,
        }
    }
}

///
/// Add an entry to the interest list of the epoll file descriptor, `epoll_file_descriptor`.
/// The entry includes the file descriptor, fd, a reference to the corresponding open
/// file description (see epoll(7) and open(2)), and the settings specified in event.
///
pub fn epoll_add(epoll_file_descriptor: i32, file_descriptor: i32, event: &EpollEvent) -> i32 {
    epoll_ctl(
        epoll_file_descriptor,
        EpollCtlAction::Add,
        file_descriptor,
        Some(event),
    )
}

///
/// Remove (deregister) the target file descriptor fd from the interest list.
/// The event argument is ignored and can be NULL (but see BUGS below).
///
pub fn epoll_delete(epoll_file_descriptor: i32, file_descriptor: i32) -> i32 {
    epoll_ctl(
        epoll_file_descriptor,
        EpollCtlAction::Delete,
        file_descriptor,
        None,
    )
}

///
///Change the settings associated with fd in the interest list to the new settings specified in event.
///
pub fn epoll_mod(epoll_file_descriptor: i32, file_descriptor: i32, event: &EpollEvent) -> i32 {
    epoll_ctl(
        epoll_file_descriptor,
        EpollCtlAction::Mod,
        file_descriptor,
        Some(event),
    )
}

///
/// This system call is used to add, modify, or remove entries
/// in the interest list of the epoll(7) instance referred to by the file descriptor `epoll_file_descriptor`.
/// It requests that the operation `operation` be performed for the target file descriptor, `file_descriptor`.
///
fn epoll_ctl(
    epoll_file_descriptor: i32,
    operation: EpollCtlAction,
    file_descriptor: i32,
    event: Option<&EpollEvent>,
) -> i32 {
    let op = operation.to_int_repr();
    let success: i32;

    let event_ptr: *const EpollEvent = event.map_or(core::ptr::null(), |e| e as *const EpollEvent);

    unsafe {
        asm!(
            "syscall",
            inout("rax") EPOLL_CTL_SYSCALL_NUM as i32 => success,
            in("rdi") epoll_file_descriptor,
            in("rsi") op,
            in("rdx") file_descriptor,
            in("r10") event_ptr,

            out("rcx") _,
            out("r11") _,
            options(nostack)
        )
    }

    success
}
