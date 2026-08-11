# SYSTEM CALLS

Notes on how Linux syscalls work, scoped to x86_64. Building understanding
bottom-up: raw syscalls first, then epoll on top.

## What a syscall is

Normal code runs in user mode (ring 3) and can't touch hardware or most
kernel state directly. A syscall is a controlled way to ask the kernel
(ring 0) to do something on your behalf. On x86_64 Linux this is the
`syscall` instruction: it triggers a fast switch into kernel mode based
on register contents, the kernel does the work, and `syscall` returns
control to the instruction right after it.

## Calling convention (x86_64 Linux)

This is a kernel ABI, distinct from the normal System V C calling
convention used for regular function calls.

Docs: [`syscall(2)`](https://man7.org/linux/man-pages/man2/syscall.2.html)
NOTES section covers this table directly.

| Purpose | Register |
|---|---|
| syscall number (in), return value (out) | `rax` |
| arg 1 | `rdi` |
| arg 2 | `rsi` |
| arg 3 | `rdx` |
| arg 4 | `r10` (**not** `rcx`) |
| arg 5 | `r8` |
| arg 6 | `r9` |

### Gotchas

- **`rcx` and `r11` are clobbered by the `syscall` instruction itself.**
  The CPU uses `rcx` to save the return address and `r11` to save
  `RFLAGS` as part of the fast-syscall mechanism. That's *why* arg 4
  moves to `r10` instead of the C-convention `rcx` — `rcx` isn't
  available. Any inline asm block issuing `syscall` must mark both
  registers as clobbered even when not used as inputs.
- **Flags are not preserved.** `syscall` overwrites `RFLAGS` (masked per
  `IA32_FMASK`), so don't assume flags survive across it.
- **`syscall` doesn't touch the stack** — unlike a normal call, no
  return address or arguments are pushed. That's specific to the fast
  `syscall` instruction (vs. the legacy 32-bit `int 0x80` path).

## Return convention

The kernel puts the result back in `rax`:
- Success: a normal non-negative value (bytes written, a new fd, etc.).
- Failure: `-errno`, a value in `[-4095, -1]`.

This is a Linux/glibc convention for interpreting the returned integer,
not a hardware one — the kernel just returns a negative number. Without
libc, userspace (i.e. this codebase) has to make that interpretation
itself: the raw `syscallN` wrappers should just return the raw `isize`
from `rax`, and callers (`write`, `exit`, etc.) decide what counts as an
error.

## Rust: shape of the `asm!` call

`core::arch::asm!` needs the syscall number to be both an input and an
output on the *same* physical register (`rax` goes in as the number,
comes out as the result). That requires `inout("rax")`, not separate
`in(...)`/`lateout(...)` operands — `asm!` doesn't allow two operands
bound to the same explicit register otherwise. The clobbered-but-unused
registers (`rcx`, `r11`) get `out("rcx") _` / `out("r11") _` — the `_`
means "don't assume this register's value survived, but I don't need to
read it out."

Docs: [Rust reference — inline
assembly](https://doc.rust-lang.org/reference/inline-assembly.html) for
`asm!` operand syntax (`in`/`out`/`inout`/`lateout`, clobbers, `options`).

Illustrative shape (not literal code — actual `syscall0..syscall6` are
implemented in `src/sys.rs`):

```rust
core::arch::asm!(
    "syscall",
    inout("rax") n => ret,
    in("rdi") a1,
    // ... remaining args in rsi, rdx, r10, r8, r9
    out("rcx") _,
    out("r11") _,
    options(nostack)
)
```

`options(nostack)` is valid because `syscall` itself doesn't push
anything. Do **not** add `preserves_flags` — flags genuinely change, as
noted above.

## Specific syscalls

### `write` — number 1

`write(fd, buf_ptr, len)`. Pointer gets cast to `usize` for the register.

Docs: [`write(2)`](https://man7.org/linux/man-pages/man2/write.2.html)

### `exit` (60) vs `exit_group` (231)

Two different syscalls exist for terminating:
- `exit` (60) terminates only the calling thread.
- `exit_group` (231) terminates the whole process (all threads).

glibc's `exit()`/`_exit()` actually call `exit_group`, not `exit`. In a
single-threaded program the two behave identically, but this project's
runtime is going to be multithreaded (see README.md), so `exit_group` is
the correct one to use from the start — using `exit` would only kill one
thread and leave the rest of the process running.

Docs: [`exit_group(2)`](https://man7.org/linux/man-pages/man2/exit_group.2.html),
[`exit(2)`](https://man7.org/linux/man-pages/man2/exit.2.html) — the
"C library/kernel differences" note on `exit(2)` is what explains the
`exit` vs `exit_group` split.

## Where syscall numbers come from

Syscall numbers are **not portable** — they're an x86_64-specific,
Linux-specific table (`arch/x86/entry/syscalls/syscall_64.tbl` in the
kernel source, also reflected in `asm/unistd_64.h`). Different on ARM,
different again for 32-bit x86. Since this project is scoped to Linux
x86_64 only, numbers are taken from that table specifically.

Docs: [`syscall_64.tbl` on
kernel.org](https://git.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git/tree/arch/x86/entry/syscalls/syscall_64.tbl)
is the authoritative source for x86_64 syscall numbers.

## Milestone 2 preview: epoll

Not yet implemented — covered here as a pointer for when the plumbing
above is proven out. `epoll_create1`, `epoll_ctl`, `epoll_wait` will
layer on the same `syscallN` primitives. Since there's no libc, the
`epoll_event` struct has to be hand-defined to match the kernel's ABI
layout exactly: `#[repr(C, packed)]` with a `u32` (events) followed by a
`u64` (data) — packed specifically because that's the real x86_64 kernel
struct layout, not the naturally-aligned layout Rust would otherwise
choose. Getting this wrong (e.g. leaving off `packed`) is a realistic way
to corrupt the struct passed to the kernel.

Docs: [`epoll(7)`](https://man7.org/linux/man-pages/man7/epoll.7.html)
(overview + `struct epoll_event` layout),
[`epoll_create1(2)`](https://man7.org/linux/man-pages/man2/epoll_create1.2.html),
[`epoll_ctl(2)`](https://man7.org/linux/man-pages/man2/epoll_ctl.2.html),
[`epoll_wait(2)`](https://man7.org/linux/man-pages/man2/epoll_wait.2.html).
