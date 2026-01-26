#!/usr/bin/env bash
cargo build
echo "" > gdb.output 
rust-gdb --command=rust_dbg_script --args target/debug/compiler tests/chapter_1/valid/multi_digit.c
