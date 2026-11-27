use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.png");

    let target = env::var("TARGET").unwrap_or_else(|_| "unknown".to_string());
    println!("cargo:rustc-env=FEATHER_BUILD_TARGET={target}");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        let png_bytes = fs::read("assets/icon.png").expect("assets/icon.png must exist");
        let chunk_len = u32::try_from(8 + png_bytes.len()).expect("icon size fits in u32");
        let total_len = 8 + chunk_len;

        let mut icns = Vec::with_capacity(total_len as usize);
        icns.extend_from_slice(b"icns");
        icns.extend_from_slice(&total_len.to_be_bytes());
        icns.extend_from_slice(b"ic08");
        icns.extend_from_slice(&chunk_len.to_be_bytes());
        icns.extend_from_slice(&png_bytes);

        let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR set by cargo"));
        fs::write(out_dir.join("Feather.icns"), icns).expect("write Feather.icns");
    }
}
