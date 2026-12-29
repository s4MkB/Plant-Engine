//! Re-read a full local experiment directory (no downloads or network).
use serde_json::Value;
use std::{path::Path, process::Command};
#[test]
#[ignore = "PLANTA_RESULTS contains 2019.rvt ... 2027.rvt and edit2019 ... edit2027"]
fn nine_structural_projects() {
    let base = std::env::var("PLANTA_RESULTS").unwrap();
    let evidence: Value =
        serde_json::from_str(include_str!("../../../evolucao/native/v3/ensaios.json")).unwrap();
    let tmp = std::env::temp_dir().join(format!("planta-versions-{}", std::process::id()));
    std::fs::create_dir(&tmp).unwrap();
    for year in 2019..=2027 {
        let e = &evidence["RVT"][year.to_string()];
        for (src, sha) in [
            (format!("{year}.rvt"), "sha256"),
            (format!("edit{year}/marca.experimental.rvt"), "sha256_saida"),
        ] {
            let dest = tmp.join(format!("{year}-{sha}"));
            let r = Command::new(env!("CARGO_BIN_EXE_planta-native-probe"))
                .arg("rvt-graph")
                .arg(Path::new(&base).join(src))
                .arg(&dest)
                .output()
                .unwrap();
            assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
            let v: Value = serde_json::from_slice(&r.stdout).unwrap();
            let mut expected = e["indice"].clone();
            assert_eq!(v["versao"], year);
            expected["fonte"] = e["edicao"][sha].clone();
            assert_eq!(v, expected);
            std::fs::remove_dir_all(dest).unwrap();
        }
    }
    std::fs::remove_dir(tmp).unwrap()
}
