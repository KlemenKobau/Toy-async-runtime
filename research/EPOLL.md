# EPOLL AND TIMERS

Milestone 2: readiness-based multiplexing. Builds on the syscall ABI
basics in `research/SYSTEM-CALLS.md` — read that first for calling
convention, `asm!` shape, and the `-errno` return convention.

## `struct epoll_event`

```
events: u32   // bitmask, e.g. EPOLLIN = 0x001 (readable)
data:   u64   // opaque tag, round-trips back to you from epoll_wait
```

`#[repr(C, packed)]` — the real kernel layout is 12 bytes (no padding
between `u32` and `u64`), not the naturally-aligned 16 bytes Rust would
pick otherwise. `data` is yours to use: tag it with the fd (or any id)
so that when `epoll_wait` hands events back, you know which one fired
without a separate lookup.

Docs: [`epoll(7)`](https://man7.org/linux/man-pages/man2/epoll_ctl.2.html)
"struct epoll_event" section.

## `epoll_ctl` — number 233

`epoll_ctl(epfd, op, fd, event_ptr) -> i32`

`op` registers/modifies/removes `fd` on `epfd`'s interest list:
- `EPOLL_CTL_ADD = 1`
- `EPOLL_CTL_DEL = 2` (event pointer ignored, can be null)
- `EPOLL_CTL_MOD = 3`

Docs: [`epoll_ctl(2)`](https://man7.org/linux/man-pages/man2/epoll_ctl.2.html)

## `epoll_wait` — number 232

`epoll_wait(epfd, events_ptr, maxevents, timeout_ms) -> i32`

Blocks until at least one registered fd is ready, then fills up to
`maxevents` entries into `events_ptr` and returns the count. `timeout_ms
= -1` blocks indefinitely; `0` polls without blocking.

Default mode is **level-triggered**: if a readable fd isn't drained
(read empty), the *next* `epoll_wait` reports it ready again
immediately. That's why draining matters below — it's not just cleanup,
it's what makes the loop advance instead of spinning on the same event.

Docs: [`epoll_wait(2)`](https://man7.org/linux/man-pages/man2/epoll_wait.2.html)

## `timerfd_create` (222) / `timerfd_settime` (223)

A timerfd is a file descriptor that becomes readable when a timer
expires — lets you drive the demo without pipes or threads.

`timerfd_create(clockid, flags) -> i32` — `clockid = CLOCK_MONOTONIC (1)`
for a timer unaffected by wall-clock changes.

`timerfd_settime(fd, flags, new_value_ptr, old_value_ptr) -> i32` — arms
it. `old_value_ptr` can be null if you don't need the previous setting.

```
timespec   { tv_sec: i64, tv_nsec: i64 }
itimerspec { it_interval: timespec, it_value: timespec }
```

`it_value` is when it first fires; `it_interval` is the repeat period
(`0` = one-shot, which is what the demo uses).

Docs: [`timerfd_create(2)`](https://man7.org/linux/man-pages/man2/timerfd_create.2.html)

## `read` — number 0

`read(fd, buf_ptr, count) -> isize`

Needed here to drain a fired timerfd: reading it returns an 8-byte
counter of how many expirations occurred. Without draining, level-
triggered epoll keeps reporting the fd ready (see above).

Docs: [`read(2)`](https://man7.org/linux/man-pages/man2/read.2.html)

## Milestone 2 demo

No task/executor abstraction yet — just the raw loop, to isolate "is
the epoll ABI usage correct" from anything about async scheduling
(that's Milestone 3):

1. `epoll_create` → `epfd`; two one-shot timerfds, e.g. 1s and 3s.
2. `epoll_ctl(ADD)` both onto `epfd`, `data` tagged with each fd.
3. Call `epoll_wait` twice (blocking, no timeout). Each time: drain the
   fired fd with `read`, `write` a message identifying which timer
   fired.
4. `exit_group(0)`.

Expected result: the 1s message prints, then the 3s one — proving
`epoll_wait` actually blocks and multiplexes rather than returning
immediately.
