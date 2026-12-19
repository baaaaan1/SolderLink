use std::{env, fs, path::PathBuf};

const FIRMWARE_KEY_ENV: &str = "SOLDERLINK_T210_FIRMWARE_PUBLIC_KEY_HEX";

fn firmware_public_key() -> Vec<u8> {
    let hex = match env::var(FIRMWARE_KEY_ENV) {
        Ok(hex) => hex,
        Err(env::VarError::NotPresent) => return Vec::new(),
        Err(error) => panic!("Could not read {FIRMWARE_KEY_ENV}: {error}"),
    };
    if hex.is_empty() {
        return Vec::new();
    }
    assert!(
        hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "{FIRMWARE_KEY_ENV} must contain exactly 64 hexadecimal characters"
    );
    let key: Vec<_> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect();
    assert!(
        key.iter().any(|byte| *byte != 0),
        "{FIRMWARE_KEY_ENV} must not be an all-zero key"
    );
    key
}

fn main() {
    println!("cargo:rerun-if-env-changed={FIRMWARE_KEY_ENV}");
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    fs::write(out_dir.join("t210-public.key"), firmware_public_key())
        .expect("Could not write the embedded T210 firmware key");
    tauri_build::build();
}
