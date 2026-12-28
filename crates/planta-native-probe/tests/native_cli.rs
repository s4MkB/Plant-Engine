//! End-to-end checks on local fixtures. No SDK or network required.
use serde_json::Value;
use std::{fs, path::Path, process::Command};
fn cli(args: &[&str], ok: bool) -> Value {
    let out = Command::new(env!("CARGO_BIN_EXE_planta-native-probe"))
        .args(args)
        .output()
        .unwrap();
    assert_eq!(
        out.status.success(),
        ok,
        "{:?}: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    if ok {
        serde_json::from_slice(&out.stdout).unwrap()
    } else {
        Value::Null
    }
}
fn path(p: &Path) -> &str {
    p.to_str().unwrap()
}
fn root(id: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("planta-native-{}-{id}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    dir
}
#[test]
fn reject_fake_extensions() {
    let d = root("invalid");
    for (cmd, name) in [
        ("cyp-inspect", "t.cyp"),
        ("rvt-marks", "t.rvt"),
        ("pln-index", "t.pln"),
    ] {
        let src = d.join(name);
        fs::write(&src, b"NOT A PROJECT").unwrap();
        cli(&[cmd, path(&src)], false);
    }
    fs::remove_dir_all(d).unwrap()
}
#[test]
fn storey_utf16_and_preservation() {
    // Synthetic BL frame: storey data with an i16 index and explicit association trailer.
    let d = root("storey");
    let mut b = vec![0; 32];
    b[..12].copy_from_slice(b"ROF FDB \x10\0\x02\0");
    b[14..16].fill(1);
    let mut payload = vec![0; 39];
    payload[..16].copy_from_slice(&0x256b04bcd6271a46a6e56fa0e8594a95u128.to_be_bytes());
    let mut data = vec![0; 10];
    data.extend(4u32.to_le_bytes());
    data.extend("Piso".encode_utf16().flat_map(u16::to_le_bytes));
    data.extend([1, 0]);
    payload[35..39].copy_from_slice(&(data.len() as u32).to_le_bytes());
    payload.extend(data);
    payload.extend(3u32.to_le_bytes());
    payload.extend([0, 0, 0]);
    let mut block = vec![0; 112];
    block[..2].copy_from_slice(b"BL");
    block[2] = 7;
    block[9] = 0xb1;
    block[10] = 0x84;
    block[11..27].fill(0x11);
    block[27] = payload.len() as u8;
    block[35..35 + payload.len()].copy_from_slice(&payload);
    b.extend(block);
    let src = d.join("model.bin");
    fs::write(&src, &b).unwrap();
    let index = cli(&["pln-index", path(&src)], true);
    assert_eq!(index["registos"][0]["id"], "Piso");
    let dest = d.join("out");
    let guid = "11".repeat(16);
    for value in ["Piso", "Piso2", ""] {
        cli(
            &["pln-id", path(&src), &guid, "Piso", value, path(&dest)],
            false,
        );
    }
    assert!(!dest.exists());
    assert_eq!(fs::read(&src).unwrap(), b);
    fs::remove_dir_all(d).unwrap()
}
#[test]
#[ignore = "requires the hash-pinned public rvt-rs corpus via PLANTA_WALLS"]
fn original_wall_mark() {
    let d = root("wall");
    let src = std::env::var("PLANTA_WALLS").unwrap();
    let dest = d.join("output");
    let args = [
        "rvt-mark",
        &src,
        "2461",
        "F1-South-Exterior",
        "MZ-South-Exterior",
        path(&dest),
    ];
    let receipt = cli(&args, true);
    assert_eq!(
        receipt["sha256"],
        "5b63607016c4d8a748bbfbd0ae4d5b9a0af42419828b66d73ccd6981654bdfa5"
    );
    assert_eq!(receipt["identidades_e_parametros_relidos"], true);
    assert_ne!(receipt["sha256"], receipt["sha256_saida"]);
    cli(&args, false);
    let output = dest.join("marca.experimental.rvt");
    let back = d.join("back");
    cli(
        &[
            "rvt-mark",
            path(&output),
            "2461",
            "MZ-South-Exterior",
            "F1-South-Exterior",
            path(&back),
        ],
        true,
    );
    fs::remove_dir_all(d).unwrap()
}
