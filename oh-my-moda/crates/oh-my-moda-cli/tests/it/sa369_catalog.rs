//! SA-369 T1、T3：內建供應商型錄只在需要時解析；`doctor` 顯示資料日期與授權。

use crate::d114_support::Sandbox;

/// 工作目錄指向一份損壞的測試型錄。
fn broken() -> Sandbox {
    let mut sb = Sandbox::new();
    sb.write("broken.jsonl", "not json\n");
    let path = sb.path("broken.jsonl");
    sb.env("OMMD_TEST_PROVIDER_CATALOG", path.to_str().unwrap());
    sb
}

/// T1：一般對話不解析型錄；對照組 `doctor` 會解析而失敗。
#[test]
fn sa369_ordinary_run_does_not_parse_the_catalog() {
    let sb = broken();
    let run = sb.run(&["-p", "hi"]);
    assert_eq!(run.code, Some(0), "{}{}", run.stdout, run.stderr);
    let doctor = sb.run(&["doctor"]);
    assert_ne!(doctor.code, Some(0), "{}{}", doctor.stdout, doctor.stderr);
    assert!(doctor.stderr.contains("provider catalog is corrupt"), "{}", doctor.stderr);
}

/// T3：`doctor` 有日期與來源；`--licenses` 與 `LICENSE` 檔逐字相同。
#[test]
fn sa369_doctor_shows_the_catalog_and_its_license() {
    let sb = Sandbox::new();
    let doctor = sb.run(&["doctor"]);
    let meta = oh_my_moda_config::provider_catalog::meta();
    let line = format!("- Data: {}, {} (MIT; ommd doctor --licenses)", meta.date, meta.source);
    assert!(doctor.stdout.contains(&line), "{}{}", doctor.stdout, doctor.stderr);
    let licenses = sb.run(&["doctor", "--licenses"]);
    assert_eq!(licenses.code, Some(0), "{}", licenses.stderr);
    assert_eq!(licenses.stdout, include_str!("../../../oh-my-moda-config/data/provider-catalog/LICENSE"));
}
