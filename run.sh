#!/usr/bin/env bash

rm -rf compiler
cargo build
cp target/debug/compiler .
./compiler tests/chapter_1/valid/multi_digit.c
