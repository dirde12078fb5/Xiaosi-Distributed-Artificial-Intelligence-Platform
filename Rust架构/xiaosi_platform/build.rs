// SPDX-License-Identifier: MIT
// Copyright (c) 2026 小思分布式人工智能平台
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // 通过 .def 导出 NvOptimusEnablement，通知 NVIDIA 驱动优先使用高性能独显。
        let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR");
        let def_path = std::path::Path::new(&out_dir).join("nvoptimus.def");
        std::fs::write(&def_path, "EXPORTS\nNvOptimusEnablement DATA\n").expect("write def");
        println!("cargo:rustc-link-arg={}", def_path.display());
    }
    println!("cargo:rerun-if-changed=build.rs");
}
