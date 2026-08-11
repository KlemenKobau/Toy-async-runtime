# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Purpose of this project

A toy async runtime built from scratch to learn OS/runtime fundamentals: driving tasks via raw Linux syscalls and threads, with multiple threads running tasks concurrently. Scope is deliberately Linux x86_64 only (see README.md) to avoid juggling multiple syscall ABIs.

## Working with the user

**The user is writing the implementation themselves, as a learning exercise.** Claude's role in this repo is to teach and review, not to write `src/` code. Explain concepts (syscall calling conventions, register ABI, struct layouts, etc.) when useful — proactively at the start of a new piece of work, or on request — and review code the user has written and bring back, but do not implement features in `src/` unless the user explicitly asks for that.

## Commands

- `cargo build` — build
- `cargo run` — build and run
- `cargo check` — fast typecheck
- `cargo clippy` — lint
- No test suite exists yet. Syscall-level work here is verified by running the binary and observing behavior (output, exit codes, epoll readiness), not automated tests — see the design doc below.

## Architecture

- `src/sys.rs` (in progress): the raw syscall layer. `syscall0`..`syscall6` wrap the x86_64 Linux `syscall` instruction directly via `core::arch::asm!` — no `libc` dependency. Calling convention: syscall number goes into `rax` and is overwritten with the return value; arguments go in `rdi, rsi, rdx, r10, r8, r9` (`r10`, not `rcx` — `rcx` and `r11` are clobbered by the `syscall` instruction itself and must be marked as such). A negative return in `[-4095, -1]` means `-errno`.
- Being built in two milestones, detailed in `docs/superpowers/specs/2026-08-11-raw-syscalls-epoll-design.md`:
  1. Raw syscall plumbing, proven out with `write` and `exit_group` (not `exit` — `exit_group` terminates the whole process, which matters once the runtime is multithreaded).
  2. `epoll_create1`/`epoll_ctl`/`epoll_wait` layered on top of the same `syscallN` primitives, with hand-defined `#[repr(C, packed)]` structs (e.g. `epoll_event`) and flag constants, since there's no libc to import them from.
- `research/SYSTEM-CALLS.md` accumulates syscall ABI notes and findings as the user learns them — check it for the current understanding of calling conventions and syscall numbers before assuming register layouts.
- Design specs for larger pieces of work live under `docs/superpowers/specs/`, following the superpowers brainstorming/writing-plans workflow.
