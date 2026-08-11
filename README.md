# TOY ASYNC RUNTIME

The goal of this project is to study how to implement an async runtime.

The runtime wishes to accomplish the following:
- use system calls to run tasks on threads
- use multiple threads to run tasks concurrently

It will limit itself to linux (x86_64) only, since I do not want to switch between multiple different system calls.
