//! AC-184-18：非測試碼中，只有 `key_policy.rs` 可以指名這兩個變數來取值。

use std::path::{Path, PathBuf};

/// 出現變數名稱但不讀取值的檔：子程序移除清單、MCP 展開的憑證名稱清單。
const NAME_ONLY: [&str; 2] = ["oh-my-moda-config/src/env.rs", "oh-my-moda-config/src/mcp_expand/credential_names.rs"];
const READER: &str = "oh-my-moda-config/src/settings/model_access/key_policy.rs";

fn sources(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let (path, name) = (entry.path(), entry.file_name());
        if path.is_dir() {
            if name != "tests" {
                sources(&path, found);
            }
        } else if path.extension().is_some_and(|e| e == "rs") && !name.to_string_lossy().ends_with("tests.rs") {
            found.push(path);
        }
    }
}

#[test]
fn ac18_only_one_place_names_the_variables() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    for krate in std::fs::read_dir(crates).unwrap().flatten() {
        sources(&krate.path().join("src"), &mut files);
    }
    let mut naming: Vec<String> = files
        .iter()
        .filter(|f| {
            let text = std::fs::read_to_string(f).unwrap();
            let code = text.lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
            code.contains("\"ANTHROPIC_API_KEY\"") || code.contains("\"ANTHROPIC_AUTH_TOKEN\"")
        })
        .map(|f| f.strip_prefix(crates).unwrap().to_string_lossy().into_owned())
        .filter(|f| !NAME_ONLY.contains(&f.as_str()))
        .collect();
    naming.sort();
    assert_eq!(naming, [READER]);
}
