//! SA-182 第 2 批整合測試（表 7～12）：`claudeMdExcludes` 與 `--add-dir`。
//! 以送給模型的請求判斷；每個「不載入」的斷言都有會出現的對照。

#![cfg(target_os = "linux")]

use crate::d217_support::stub::*;
use crate::d217_support::*;
use serde_json::{Value, json};
use std::os::unix::fs::symlink;

const PROMPT: &str = "SA182-BATCH2";
const RULE_TEXT: &str = "PROJ-RULE";
const RULE_REL: &str = ".claude/rules/p.md";

fn sandbox(files: &[(&str, &str)]) -> Sandbox {
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("proj/.git")).unwrap();
    for (rel, text) in files {
        write(&sb, rel, text);
    }
    sb
}

fn write(sb: &Sandbox, rel: &str, text: &str) {
    let path = sb.path(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn call(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

fn read(id: &str, path: &str) -> Value {
    call(id, "read", json!({"path": path}))
}

/// 如 `crate::sa182_rules::print`，但可傳入環境變數（--settings、--add-dir 閘門）。
#[track_caller]
fn print_with_env(
    sb: &Sandbox,
    replies: Vec<Vec<Value>>,
    args: &[&str],
    envs: &[(&str, &str)],
) -> Vec<Value> {
    let total = replies.len() + 1;
    let (stub, port) = Stub::start(replies.into_iter().map(Reply::Json).collect());
    assert!(
        sb.print(
            port,
            &[&["-p", PROMPT, "--permission-mode", "bypassPermissions"], args].concat(),
            envs
        ),
        "{args:?}"
    );
    (1..=total).map(|n| stub.request(n)).collect()
}

fn rule_abs(sb: &Sandbox) -> String {
    sb.path(RULE_REL).to_string_lossy().to_string()
}

/// `text` 在請求序列化後出現的次數。
fn count(request: &Value, text: &str) -> usize {
    request.to_string().matches(text).count()
}

/// 對照：不設定 claudeMdExcludes 時，專案規則會載入於啟動請求。
fn baseline_loaded(sb: &Sandbox) -> bool {
    count(&print_with_env(sb, vec![], &[], &[])[0], RULE_TEXT) > 0
}

/// 表 7：claudeMdExcludes 分別放在使用者、專案、local、managed、`--settings`，
/// 規則都不載入；對照：不設定時有。
#[test]
fn sa182_claude_md_excludes_all_layers() {
    // 對照：不設定
    {
        let sb = sandbox(&[(RULE_REL, RULE_TEXT), ("src/api/x.ts", "x\n")]);
        assert!(baseline_loaded(&sb), "不設定時規則應載入");
    }
    // 使用者層
    {
        let sb = sandbox(&[(RULE_REL, RULE_TEXT), ("src/api/x.ts", "x\n")]);
        sb.settings(json!({"claudeMdExcludes": [rule_abs(&sb)]}));
        let sent = print_with_env(&sb, vec![], &[], &[]);
        assert_eq!(count(&sent[0], RULE_TEXT), 0, "使用者層應排除");
    }
    // 專案層
    {
        let sb = sandbox(&[(RULE_REL, RULE_TEXT), ("src/api/x.ts", "x\n")]);
        write(&sb, "ommd.json", &json!({"claudeMdExcludes": [rule_abs(&sb)]}).to_string());
        let sent = print_with_env(&sb, vec![], &[], &[]);
        assert_eq!(count(&sent[0], RULE_TEXT), 0, "專案層應排除");
    }
    // local 層
    {
        let sb = sandbox(&[(RULE_REL, RULE_TEXT), ("src/api/x.ts", "x\n")]);
        write(
            &sb,
            ".claude/settings.local.json",
            &json!({"claudeMdExcludes": [rule_abs(&sb)]}).to_string(),
        );
        let sent = print_with_env(&sb, vec![], &[], &[]);
        assert_eq!(count(&sent[0], RULE_TEXT), 0, "local 層應排除");
    }
    // managed 層
    {
        let sb = sandbox(&[(RULE_REL, RULE_TEXT), ("src/api/x.ts", "x\n")]);
        write(&sb, "managed.json", &json!({"claudeMdExcludes": [rule_abs(&sb)]}).to_string());
        let sent = print_with_env(&sb, vec![], &[], &[]);
        assert_eq!(count(&sent[0], RULE_TEXT), 0, "managed 層應排除");
    }
    // --settings（custom 層）
    {
        let sb = sandbox(&[(RULE_REL, RULE_TEXT), ("src/api/x.ts", "x\n")]);
        let settings_path = sb.path("custom.json");
        std::fs::write(
            &settings_path,
            json!({"claudeMdExcludes": [rule_abs(&sb)]}).to_string(),
        )
        .unwrap();
        let sent = print_with_env(
            &sb,
            vec![],
            &[],
            &[("OMMD_SETTINGS_FILE", settings_path.to_str().unwrap())],
        );
        assert_eq!(count(&sent[0], RULE_TEXT), 0, "--settings 應排除");
    }
}

/// 表 8：規則是符號連結，以連結路徑、以目標路徑各一次，都不載入。
#[test]
fn sa182_claude_md_excludes_symlink() {
    // 以連結路徑排除
    {
        let sb = sandbox(&[("out/rule.md", "RULE")]);
        symlink(sb.path("out/rule.md"), sb.path(".claude/rules/link.md")).unwrap();
        sb.settings(json!({"claudeMdExcludes": [sb.path(".claude/rules/link.md").to_string_lossy().to_string()]}));
        let sent = print_with_env(&sb, vec![], &[], &[]);
        assert_eq!(count(&sent[0], "RULE"), 0, "連結路徑應排除");
    }
    // 以目標路徑排除
    {
        let sb = sandbox(&[("out/rule.md", "RULE")]);
        symlink(sb.path("out/rule.md"), sb.path(".claude/rules/link.md")).unwrap();
        sb.settings(json!({"claudeMdExcludes": [sb.path("out/rule.md").to_string_lossy().to_string()]}));
        let sent = print_with_env(&sb, vec![], &[], &[]);
        assert_eq!(count(&sent[0], "RULE"), 0, "目標路徑應排除");
    }
}

/// 表 9：排除專案的 `AGENTS.md`，該檔有 `@inc.md`，兩者都不載入，使用者層照常。
#[test]
fn sa182_claude_md_excludes_agents_md_with_import() {
    let sb = sandbox(&[
        ("AGENTS.md", "PROJ-AGENTS @inc.md"),
        ("inc.md", "INC"),
        ("home/.claude/AGENTS.md", "USER-AGENTS"),
        ("src/api/x.ts", "x\n"),
    ]);
    sb.settings(json!({"claudeMdExcludes": [sb.path("AGENTS.md").to_string_lossy().to_string()]}));
    let sent = print_with_env(&sb, vec![], &[], &[]);
    let launch = sent[0].to_string();
    assert!(!launch.contains("PROJ-AGENTS"), "被排除的 AGENTS.md 不載入");
    assert!(!launch.contains("INC"), "其匯入的 inc.md 也不載入");
    assert!(launch.contains("USER-AGENTS"), "使用者層照常");
}

/// 表 10：`claudeMdExcludes: 5`（型別錯誤，略過）、`[5, "<有效路徑>"]`（有效項目生效）。
#[test]
fn sa182_claude_md_excludes_type_errors() {
    // 型別錯誤：整個項目略過，不影響其他設定，規則照常載入
    {
        let sb = sandbox(&[(RULE_REL, RULE_TEXT), ("src/api/x.ts", "x\n")]);
        sb.settings(json!({"claudeMdExcludes": 5}));
        let sent = print_with_env(&sb, vec![], &[], &[]);
        assert!(count(&sent[0], RULE_TEXT) > 0, "型別錯誤時規則應照常載入");
    }
    // 陣列中混入非字串：數字略過，有效路徑生效
    {
        let sb = sandbox(&[(RULE_REL, RULE_TEXT), ("home/.claude/rules/u.md", "USER-RULE"), ("src/api/x.ts", "x\n")]);
        let abs = rule_abs(&sb);
        sb.settings(json!({"claudeMdExcludes": [5, abs]}));
        let sent = print_with_env(&sb, vec![], &[], &[]);
        let launch = sent[0].to_string();
        assert_eq!(count(&sent[0], RULE_TEXT), 0, "有效路徑應被排除");
        assert!(launch.contains("USER-RULE"), "其他規則照常");
    }
}

/// 表 11：`--add-dir dir2` 加環境變數；不加環境變數。
/// 有：指示檔與沒有 `paths` 的規則載入；帶 `paths` 的即使讀取符合檔案也沒有。
/// 無：全都沒有。
#[test]
fn sa182_add_dir_with_env_var() {
    let sb = sandbox(&[
        ("dir2/CLAUDE.md", "DIR2-CLAUDE"),
        ("dir2/.claude/rules/nop.md", "NOP-RULE"),
        ("dir2/.claude/rules/scoped.md", "---\npaths: [\"match.txt\"]\n---\nSCOPED-RULE"),
        ("dir2/match.txt", "match"),
    ]);
    let dir2 = sb.path("dir2").to_string_lossy().to_string();

    // 開啟環境變數
    let sent = print_with_env(
        &sb,
        vec![vec![read("t1", "dir2/match.txt")]],
        &["--add-dir", &dir2],
        &[("CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD", "1")],
    );
    let launch = sent[0].to_string();
    let followed = sent[1].to_string();
    assert!(launch.contains("DIR2-CLAUDE"), "加-dir 指示檔應載入");
    assert!(launch.contains("NOP-RULE"), "無 paths 規則應載入");
    assert!(!launch.contains("SCOPED-RULE"), "有 paths 規則不應載入");
    assert!(!followed.contains("SCOPED-RULE"), "讀取符合檔案後，有 paths 規則仍不應載入");

    // 不開啟環境變數：全都沒有
    let sent = print_with_env(
        &sb,
        vec![vec![read("t1", "dir2/match.txt")]],
        &["--add-dir", &dir2],
        &[],
    );
    let launch = sent[0].to_string();
    let followed = sent[1].to_string();
    assert!(!launch.contains("DIR2-CLAUDE"), "未開啟時指示檔不應載入");
    assert!(!launch.contains("NOP-RULE"));
    assert!(!launch.contains("SCOPED-RULE"));
    assert!(!followed.contains("SCOPED-RULE"));
}

/// 表 12：`--bare --add-dir dir2`，有無環境變數，請求相同，與 main 的行為一致。
#[test]
fn sa182_add_dir_bare_env_var() {
    let sb = sandbox(&[("dir2/CLAUDE.md", "DIR2-CLAUDE")]);
    let dir2 = sb.path("dir2").to_string_lossy().to_string();

    let with_env = print_with_env(
        &sb,
        vec![],
        &["--bare", "--add-dir", &dir2],
        &[("CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD", "1")],
    );
    let without_env = print_with_env(
        &sb,
        vec![],
        &["--bare", "--add-dir", &dir2],
        &[],
    );
    let main_mode = print_with_env(
        &sb,
        vec![],
        &["--add-dir", &dir2],
        &[("CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD", "1")],
    );

    let with = with_env[0].to_string();
    let without = without_env[0].to_string();
    let main_req = main_mode[0].to_string();

    assert_eq!(with, without, "裸模式有無環境變數請求應相同");
    assert!(with.contains("DIR2-CLAUDE"), "裸模式應載入 --add-dir 指示檔");
    assert!(main_req.contains("DIR2-CLAUDE"), "非裸模式開啟環境變數時亦應載入");
    assert_eq!(with, main_req, "裸模式行為應與 main 一致");
}
