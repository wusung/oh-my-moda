//! D-329：安裝紀錄損壞時，任何來源的 `plugin install` 都以結束碼 1 停止，不改動該檔。
//!
//! HOME、暫存目錄與設定檔都在沙盒內；不使用真實 HOME。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d263_plugin_placeholders/harness.rs"]
mod harness;

use harness::{Run, Sandbox};
use serde_json::{json, Value};
use std::fs;

struct Env {
    s: Sandbox,
}

impl Env {
    fn new() -> Self {
        let s = Sandbox::new();
        s.put("settings.json", "{}");
        fs::create_dir(s.root.join("systmp")).unwrap();
        // 第一次安裝時外掛根目錄還不存在。
        fs::remove_dir(s.root.join("home/.ommd/plugins")).unwrap();
        Self { s }
    }

    fn ommd(&self, args: &[&str]) -> Run {
        let settings = self.s.path("settings.json");
        let tmp = self.s.path("systmp");
        let vars = [
            ("OMMD_SETTINGS_FILE", settings.as_str()),
            ("TMPDIR", tmp.as_str()),
            ("NO_PROXY", "127.0.0.1"),
        ];
        self.s.ommd_with(args, &vars)
    }

    fn install(&self, source: &str) -> Run {
        self.ommd(&["plugin", "install", source])
    }

    fn registry(&self) -> String {
        self.s.read("home/.ommd/plugins/registry.json")
    }

    fn set_registry(&self, content: &str) {
        self.s.put("home/.ommd/plugins/registry.json", content);
    }

    /// 註冊本機 marketplace，讓純名稱能在其中找到外掛。
    fn setup_marketplace(&self, mk_name: &str, plugin_name: &str) {
        let mk = self.s.root.join("mk");
        fs::create_dir_all(mk.join(".claude-plugin")).unwrap();
        let manifest = json!({"name": mk_name, "plugins": [{"name": plugin_name}]});
        fs::write(mk.join(".claude-plugin/marketplace.json"), manifest.to_string()).unwrap();
        let settings = serde_json::json!({
            "extraKnownMarketplaces": {
                mk_name: {"source": {"source": "directory", "path": mk.to_string_lossy()}}
            }
        });
        self.s.put("home/.ommd/settings.json", settings.to_string());
    }

    /// 建立含 install 命令的本地外掛，回傳其目錄路徑。
    fn plugin_with_install(&self, name: &str, install_cmd: &str) -> String {
        self.s.put(
            &format!("proj/{name}/.claude-plugin/plugin.json"),
            json!({"name": name}),
        );
        self.s.put(
            &format!("proj/{name}/skills/a/SKILL.md"),
            &format!("---\nname: {name}\ndescription: d\ninstall: {install_cmd}\n---\nbody"),
        );
        self.s.path(&format!("proj/{name}"))
    }

    /// 純本地外掛（無 install 命令）。
    fn plugin(&self, name: &str) -> String {
        self.s.plugin(name)
    }
}

/// 斷言安裝被攔截：結束碼 1、stderr 含 PLG_INSTALL_REGISTRY_READ、registry 不變、stdout 無「已安裝」。
fn assert_blocked(env: &Env, source: &str, before: &str, case: &str) {
    let run = env.install(source).code(1);
    assert!(
        run.stderr.contains("PLG_INSTALL_REGISTRY_READ"),
        "{case}：stderr 應含 PLG_INSTALL_REGISTRY_READ\n{}",
        run.stderr
    );
    assert_eq!(env.registry(), before, "{case}：registry 不應變動\n{}", run.all());
    assert!(
        !run.stdout.contains("已安裝"),
        "{case}：stdout 不應含「已安裝」\n{}",
        run.stdout
    );
}

/// 五種來源 × 三種損壞內容，每種都應被攔截且 registry 不變。
#[test]
fn every_source_leaves_a_damaged_registry_alone() {
    let env = Env::new();

    // 五種來源
    let local = env.plugin("demo");
    env.s.publish("demo", "v1");
    let git_url = "https://github.com/owner/demo.git";
    let at_source = "demo@somewhere";
    env.setup_marketplace("d093mk", "d093pl");
    let marketplace_name = "d093pl";
    let unknown_name = "nonexist-demo";

    let sources: &[(&str, &str)] = &[
        ("本機目錄", local.as_str()),
        ("git", git_url),
        ("name@marketplace", at_source),
        ("marketplace 純名稱", marketplace_name),
        ("不在 marketplace 的純名稱", unknown_name),
    ];

    // 三種損壞內容
    let corrupted: &[(&str, &str)] = &[
        ("{not json", "{not json"),
        ("空檔", ""),
        ("截斷的合法內容", r#"{"plugins":[{"name":"kept""#),
    ];

    for (source_label, source) in sources {
        for (corrupt_label, content) in corrupted {
            let case = format!("{source_label} / {corrupt_label}");
            env.set_registry(content);
            let before = env.registry();
            assert_blocked(&env, source, &before, &case);
        }
    }
}

/// 對照：紀錄正常、已有一筆 `kept` 時，前四種來源都能正常安裝，registry 同時有 `kept` 與新項目。
#[test]
fn normal_registry_installs_all_sources() {
    let env = Env::new();

    let kept = json!({"plugins": [{"name": "kept", "version": "", "enabled": true, "source": "default", "installed_at": "1"}]}).to_string();

    let local = env.plugin("demo-local");
    env.s.publish("demo", "v1");
    let git_url = "https://github.com/owner/demo.git";
    env.setup_marketplace("d093mk", "d093pl");

    for source in [local.as_str(), git_url, "d093pl", "demo@somewhere"] {
        env.set_registry(&kept);
        let run = env.install(source).code(0);
        let entries: Value = serde_json::from_str(&env.registry()).unwrap();
        let plugins = entries["plugins"].as_array().unwrap();
        assert!(
            plugins.iter().any(|p| p["name"] == "kept"),
            "{source}：kept 應保留\n{}",
            run.all()
        );
        assert!(
            plugins.iter().any(|p| p["name"] != "kept"),
            "{source}：新項目應寫入\n{}",
            run.all()
        );
        assert_eq!(plugins.len(), 2, "{source}：應有兩筆\n{}", run.all());
    }
}

/// 本地外掛的 install 命令不應執行；git 來源不應 clone。
#[test]
fn nothing_runs_when_the_registry_is_damaged() {
    let env = Env::new();
    let marker = env.s.root.join("tmp").join("install-marker");

    // 損壞的紀錄
    env.set_registry("{not json");

    // 本地外掛的 install 命令寫標記檔
    let command = serde_json::to_string(&format!("touch {}", marker.display())).unwrap();
    let plugin = env.plugin_with_install("demo", &command);
    let run = env.install(&plugin).code(1);
    assert!(
        run.stderr.contains("PLG_INSTALL_REGISTRY_READ"),
        "{}",
        run.stderr
    );
    assert!(!marker.exists(), "損壞時標記檔不應建立\n{}", run.all());

    // 對照：紀錄正常 → 標記檔存在
    fs::remove_file(&marker).ok();
    env.set_registry(
        &json!({"plugins": []}).to_string(),
    );
    let run = env.install(&plugin).code(0);
    assert!(marker.exists(), "正常時標記檔應建立\n{}", run.all());

    // git 來源在紀錄損壞時 plugins/git 不應存在
    env.s.publish("demo-git", "v1");
    env.set_registry("{not json");
    let git_dir = env.s.root.join("home/.ommd/plugins/git");
    let run = env.install("https://github.com/owner/demo-git.git").code(1);
    assert!(
        run.stderr.contains("PLG_INSTALL_REGISTRY_READ"),
        "{}",
        run.stderr
    );
    assert!(!git_dir.exists(), "損壞時 git 安裝目錄不應建立\n{}", run.all());

    // 對照：紀錄正常 → 有 clone
    env.set_registry(&json!({"plugins": []}).to_string());
    let run = env.install("https://github.com/owner/demo-git.git").code(0);
    assert!(git_dir.exists(), "正常時 git 安裝目錄應建立\n{}", run.all());
}

/// 外掛的 install 命令把安裝紀錄改寫成 `{broken`：寫入前重讀應攔截，registry 內容不變。
#[test]
fn a_registry_damaged_during_install_is_not_overwritten() {
    let env = Env::new();
    let registry_path = env.s.root.join("home/.ommd/plugins/registry.json");

    // 正常的安裝紀錄，含一筆 kept
    env.set_registry(
        &json!({"plugins": [{"name": "kept", "version": "", "enabled": true, "source": "default", "installed_at": "1"}]}).to_string(),
    );

    // 安裝命令會把紀錄寫成 {broken（絕對路徑，YAML 值以 serde_json::to_string 產生）
    let command =
        serde_json::to_string(&format!("printf '{{broken' > {}", registry_path.display())).unwrap();
    let plugin = env.plugin_with_install("demo", &command);

    let run = env.install(&plugin).code(1);
    assert!(
        run.stderr.contains("PLG_INSTALL_REGISTRY_READ"),
        "{}",
        run.stderr
    );
    assert_eq!(env.registry(), "{broken", "registry 內容應仍是 {{broken\n{}", run.all());
    assert!(!run.stdout.contains("已安裝"), "{}", run.stdout);

    // 對照：命令改成 true → 正常安裝
    env.set_registry(
        &json!({"plugins": [{"name": "kept", "version": "", "enabled": true, "source": "default", "installed_at": "1"}]}).to_string(),
    );
    let command = serde_json::to_string("true").unwrap();
    let plugin = env.plugin_with_install("demo-true", &command);
    let run = env.install(&plugin).code(0);
    assert!(run.stdout.contains("已安裝並啟用"), "{}", run.all());
    let entries: Value = serde_json::from_str(&env.registry()).unwrap();
    let plugins = entries["plugins"].as_array().unwrap();
    assert_eq!(plugins.len(), 2, "對照：應有兩筆\n{}", run.all());
}
