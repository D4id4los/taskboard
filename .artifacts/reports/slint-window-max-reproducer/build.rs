// SPDX-License-Identifier: MIT OR Apache-2.0

#![forbid(unsafe_code)]

fn main() {
    slint_build::compile("repro.slint").expect("compile repro.slint");
}
