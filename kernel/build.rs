// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors
// SPDX-FileCopyrightText: 2026 Leo Lee

//! Build the C helpers for seL4 boot information and frame creation.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let source = "src/c/bootinfo.c";
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is missing"));
    let object = out_dir.join("bootinfo.o");
    let library = out_dir.join("libbootinfo.a");

    println!("cargo:rerun-if-changed={source}");

    // Match the freestanding x86-64 root task and its stack conventions.
    let mut gcc = Command::new("gcc");
    gcc.args([
        "-std=gnu17", // libsel4's x86-64 syscall stubs use GNU inline assembly.
        "-O2",
        "-mgeneral-regs-only",
        "-ffreestanding",
        "-fno-stack-protector",
        "-mno-red-zone",
        "-fno-pie",
        "-Wall",
        "-Wextra",
    ]);

    // Use the headers generated for the same seL4 kernel as the boot ISO.
    let sel4 = "../third_party/sel4/libsel4";
    let build = "../build/sel4/x86_64-debug";

    for dir in [
        format!("{sel4}/include"),
        format!("{sel4}/arch_include/x86"),
        format!("{sel4}/sel4_arch_include/x86_64"),
        format!("{sel4}/sel4_plat_include/pc99"),
        format!("{sel4}/mode_include/64"),
        format!("{build}/gen_config"),
        format!("{build}/libsel4/autoconf"),
        format!("{build}/libsel4/gen_config"),
        format!("{build}/libsel4/include"),
        format!("{build}/libsel4/arch_include/x86"),
        format!("{build}/libsel4/sel4_arch_include/x86_64"),
    ] {
        println!("cargo:rerun-if-changed={dir}");
        gcc.arg("-I").arg(dir);
    }

    // Compile the C helper without linking a host executable.
    let status = gcc
        .arg("-c")
        .arg(source)
        .arg("-o")
        .arg(&object)
        .status()
        .expect("failed to run gcc");
    assert!(status.success(), "failed to compile bootinfo.c");

    // Package the object for static linking into the root task.
    let status = Command::new("ar")
        .arg("rcs")
        .arg(&library)
        .arg(&object)
        .status()
        .expect("failed to run ar");
    assert!(status.success(), "failed to create libbootinfo.a");

    // Cargo resolves the library name to libbootinfo.a in OUT_DIR.
    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=bootinfo");
}
