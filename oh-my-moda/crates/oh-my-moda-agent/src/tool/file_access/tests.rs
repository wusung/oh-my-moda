use super::*;
use crate::tool::{EditTool, FsTool, GlobTool, GrepTool, ReadTool, WriteTool};
use oh_my_moda_config::path_rules::Roots;
use oh_my_moda_config::settings::{PermissionMode, PermissionsSettings, Settings};
use std::sync::Arc;

fn hidden(rule: &str, start: &Path) -> HiddenPaths {
    let permissions = PermissionsSettings { deny: vec![rule.to_string()], ..Default::default() };
    HiddenPaths::new(&permissions, &Roots { start: start.to_path_buf(), ..Default::default() })
}

/// 帶路徑參數的內建工具一定要宣告；日後新增工具漏掉時在這裡失敗。
#[test]
fn every_builtin_tool_with_a_path_argument_declares_its_file_use() {
    let manager = Arc::new(crate::subagent::SubagentManager::new(Settings::default()));
    let plan = crate::plan_mode::PlanModeState::new(PermissionMode::Manual);
    let tools = crate::agent::get_ommd_default_tools(manager, Arc::new(Settings::default()), plan);
    let mut declared = Vec::new();
    for tool in &tools {
        let schema = tool.input_schema();
        let has = |key: &str| schema["properties"].get(key).is_some();
        let sample = json!({"path": "a", "file_path": "a", "notebook_path": "a", "pattern": "a", "operation": "read"});
        let used = tool.file_use(&sample);
        if ["path", "file_path", "notebook_path", "directory", "dir", "file"].iter().any(|k| has(k)) || has("pattern") {
            assert_ne!(used, FileUse::Undeclared, "{} 有路徑參數但沒有覆寫 Tool::file_use", tool.name());
        }
        if !matches!(used, FileUse::Undeclared | FileUse::None) {
            declared.push(tool.name());
        }
    }
    declared.sort();
    assert_eq!(declared, ["edit", "fs", "glob", "grep", "read", "write"]);
}

#[test]
fn declares_kind_per_operation() {
    let kind = |tool: &dyn Tool, args: Value| FileTarget::resolve(tool, &args, Path::new("/p"), None).map(|t| (t.kind, t.path));
    let at = |p: &str| PathBuf::from(p);
    assert_eq!(kind(&ReadTool, json!({"path": "./a//b/../c"})), Some((AccessKind::Read, at("/p/a/c"))));
    assert_eq!(kind(&WriteTool, json!({"path": "a"})), Some((AccessKind::Write, at("/p/a"))));
    assert_eq!(kind(&EditTool, json!({"path": "/x/"})), Some((AccessKind::Write, at("/x"))));
    assert_eq!(kind(&GrepTool, json!({"path": "."})), Some((AccessKind::Search, at("/p"))));
    assert_eq!(kind(&FsTool, json!({"operation": "list"})), Some((AccessKind::List, at("/p"))));
    assert_eq!(kind(&FsTool, json!({"operation": "write", "path": "a"})), Some((AccessKind::Write, at("/p/a"))));
    assert_eq!(kind(&GlobTool, json!({"pattern": "s/../t/*.rs"})), Some((AccessKind::Search, at("/p/t"))));
    assert_eq!(kind(&ReadTool, json!({"path": ""})), None);
    assert_eq!(kind(&ReadTool, json!({})), None);
}

#[test]
fn gate_args_are_rewritten_only_when_the_text_is_ambiguous() {
    let gate = |tool: &dyn Tool, args: Value| {
        FileTarget::resolve(tool, &args, Path::new("/p"), Some(Path::new("/h"))).unwrap().gate_args(&args)
    };
    assert_eq!(gate(&ReadTool, json!({"path": "./a"})), json!({"path": "./a"}));
    assert_eq!(gate(&ReadTool, json!({"path": "l/../a"})), json!({"path": "/p/a"}));
    assert_eq!(gate(&ReadTool, json!({"path": "~/a"})), json!({"path": "/h/a"}));
    assert_eq!(gate(&GlobTool, json!({"pattern": "~/a/*"})), json!({"pattern": "/h/a/*"}));
}

/// 沒有規則時，經由正規化路徑執行的輸出必須與直接以原參數執行相同。
#[tokio::test]
async fn output_is_unchanged_without_rules() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for f in ["a.txt", "s/b.txt", "s/d/c.txt", "o[1]/e.txt"] {
        std::fs::create_dir_all(root.join(f).parent().unwrap()).unwrap();
        std::fs::write(root.join(f), format!("hit {}\n", root.display())).unwrap();
    }
    // glob、grep 以行程的工作目錄解析相對路徑；測試不改 cwd，改用由 cwd 到暫存目錄的相對路徑。
    let cwd = std::env::current_dir().unwrap();
    let up = "../".repeat(cwd.components().count() - 1);
    let rel = format!("{up}{}", root.strip_prefix("/").unwrap().display());
    let abs = root.display().to_string();
    let mut cases: Vec<(Arc<dyn Tool>, Value)> = Vec::new();
    for base in [&rel, &abs] {
        for tail in ["*.txt", "**/*.txt", "**", "s/*", "s//*.txt", "s/./*.txt", "s/", "a.txt", "s/*/", "none/*", "o[[]1]/*"] {
            cases.push((Arc::new(GlobTool), json!({"pattern": format!("{base}/{tail}")})));
        }
        for tail in ["", "/", "/s", "/s/", "/a.txt", "/none", "/o[1]"] {
            cases.push((Arc::new(GrepTool), json!({"pattern": "hit", "path": format!("{base}{tail}")})));
            cases.push((Arc::new(FsTool), json!({"operation": "list", "path": format!("{base}{tail}")})));
            cases.push((Arc::new(ReadTool), json!({"path": format!("{base}{tail}")})));
        }
    }
    for pattern in ["*.toml", "./*.toml", "src/*.rs", "./src/tool/*.rs", "Cargo.toml", "./Cargo.toml", "src/", "**/loop_.rs"] {
        cases.push((Arc::new(GlobTool), json!({ "pattern": pattern })));
    }
    for path in ["src/tool", "./src/tool/", "src/tool/read.rs", ".//src/tool"] {
        cases.push((Arc::new(GrepTool), json!({"pattern": "ReadTool", "path": path})));
    }
    for (tool, args) in cases {
        let show = |r: anyhow::Result<Value>| r.map_err(|e| format!("{e:#}"));
        let mut before = show(tool.invoke(args.clone()).await);
        let target = FileTarget::resolve(tool.as_ref(), &args, &cwd, None).unwrap();
        let mut after = show(target.invoke(tool.as_ref(), &args, &HiddenPaths::default()).await);
        for out in [&mut before, &mut after] {
            for key in ["matches", "entries"] {
                if let Some(list) = out.as_mut().ok().and_then(|v| v.get_mut(key)).and_then(Value::as_array_mut) {
                    list.sort_by_key(|v| v.to_string());
                }
            }
        }
        assert_eq!(before, after, "{} {args}", tool.name());
    }
}

/// 檔案內容剛好含工作目錄的絕對路徑時，不得被改寫。
#[test]
fn relabel_leaves_file_content_alone() {
    let args = json!({"pattern": "x", "path": "."});
    let target = FileTarget::resolve(&GrepTool, &args, Path::new("/p"), None).unwrap();
    assert_eq!(target.relabel("/p/a:1:see /p/b"), "./a:1:see /p/b");
    let args = json!({"path": "s"});
    let target = FileTarget::resolve(&ReadTool, &args, Path::new("/p"), None).unwrap();
    assert_eq!(target.relabel("File does not exist: /p/s"), "File does not exist: s");
}

/// 被擋的檔案不可先讀再濾：讀不到的檔案若被開啟，會出現在 `errors`。
#[cfg(unix)]
#[tokio::test]
async fn hidden_files_are_never_opened() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    std::fs::create_dir(root.join("vault")).unwrap();
    for f in ["ok.txt", "secret.txt", "vault/k.txt"] {
        std::fs::write(root.join(f), "TOP").unwrap();
    }
    std::fs::set_permissions(root.join("secret.txt"), std::fs::Permissions::from_mode(0o000)).unwrap();
    std::fs::set_permissions(root.join("vault"), std::fs::Permissions::from_mode(0o000)).unwrap();
    let permissions = PermissionsSettings { deny: vec!["Read(secret.txt)".into(), "Read(vault/**)".into()], ..Default::default() };
    let hidden = HiddenPaths::new(&permissions, &Roots { start: root.clone(), ..Default::default() });
    let args = json!({"pattern": "TOP", "path": "."});
    let target = FileTarget::resolve(&GrepTool, &args, &root, None).unwrap();
    let out = target.invoke(&GrepTool, &args, &hidden).await.unwrap();
    std::fs::set_permissions(root.join("vault"), std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(out, json!({"matches": ["./ok.txt:1:TOP"]}));
}

#[tokio::test]
async fn search_and_list_tools_skip_hidden_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for f in ["ok.txt", "secret.txt"] {
        std::fs::write(root.join(f), "TOP").unwrap();
    }
    let hidden = hidden("Read(secret.txt)", &root);
    let tools: [(Arc<dyn Tool>, Value); 3] = [
        (Arc::new(GrepTool), json!({"pattern": "TOP", "path": "."})),
        (Arc::new(GlobTool), json!({"pattern": "*"})),
        (Arc::new(FsTool), json!({"operation": "list"})),
    ];
    for (tool, args) in tools {
        let target = FileTarget::resolve(tool.as_ref(), &args, &root, None).unwrap();
        let out = target.invoke(tool.as_ref(), &args, &hidden).await.unwrap().to_string();
        assert!(out.contains("ok.txt") && !out.contains("secret"), "{}: {out}", tool.name());
    }
}
