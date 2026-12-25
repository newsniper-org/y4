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
    println!("cargo:rerun-if-changed=linker.ld");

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
        "-ftls-model=local-exec",
        "-Wall",
        "-Wextra",
    ]);

    for dir in sel4_headers() {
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

// The host-side thread test and the boot task use the same generated ABI.
fn sel4_headers() -> [String; 11] {
    let sel4 = "../third_party/sel4/libsel4";
    let build = "../build/sel4/x86_64-debug";
    [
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
    ]
}

// Run with `just boot-thread-test` on the host, outside the no_std binary.
#[cfg(test)]
#[path = "src/entry.rs"]
mod entry;

#[test]
fn isolated_ipc_buffers() {
    let mut gcc = Command::new("gcc");
    for dir in sel4_headers() {
        gcc.arg("-I").arg(dir);
    }
    let binary = "target/boot-ipc-test";
    let status = gcc
        .args(["-std=gnu17", "-O2", "-Wall", "-Wextra", "-pthread"])
        .args(["tests/boot_ipc.c", "-o", binary])
        .status()
        .unwrap();
    assert!(status.success());
    assert!(Command::new(binary).status().unwrap().success());
}
