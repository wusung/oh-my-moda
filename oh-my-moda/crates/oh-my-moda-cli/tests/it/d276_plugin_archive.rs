//! D-276：從 `.zip`（網址或本機檔案）安裝的外掛存到 ommd 管理的目錄，下一個會話能使用；失敗時不留下任何東西。
//!
//! HOME、暫存目錄與設定檔都在沙盒內；外掛下載與模型都是 127.0.0.1 stub，金鑰為假值。
//! 「能使用」以下一個會話送給模型的請求是否列出該技能判定。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d263_plugin_placeholders/harness.rs"]
mod harness;
#[path = "d276_plugin_archive/failures.rs"]
mod failures;
#[path = "d276_plugin_archive/stub.rs"]
mod stub;

use harness::{Run, Sandbox};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use stub::{plugin_zip, zip_of, Stub};

struct Env {
    s: Sandbox,
    stub: Stub,
}

impl Env {
    fn new() -> Self {
        let s = Sandbox::new();
        s.put("settings.json", "{}");
        fs::create_dir(s.root.join("systmp")).unwrap();
        // 第一次安裝時外掛根目錄還不存在。
        fs::remove_dir(s.root.join("home/.ommd/plugins")).unwrap();
        Self { s, stub: Stub::start() }
    }

    fn ommd(&self, args: &[&str]) -> Run {
        let (base, settings, tmp) = (self.stub.url(""), self.s.path("settings.json"), self.s.path("systmp"));
        let vars = [
            ("OMMD_BASE_URL", base.as_str()),
            ("OMMD_SETTINGS_FILE", &settings),
            ("TMPDIR", &tmp),
            ("NO_PROXY", "127.0.0.1"),
        ];
        self.s.ommd_with(args, &vars)
    }

    fn install(&self, source: &str) -> Run {
        self.ommd(&["plugin", "install", source])
    }

    /// 寫入 `proj/<rel>` 並回傳絕對路徑。
    fn zip(&self, rel: &str, bytes: &[u8]) -> String {
        let path = self.s.root.join("proj").join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        path.display().to_string()
    }

    /// 開新會話，回傳送給模型的全部請求。
    fn session(&self) -> String {
        self.stub.clear();
        self.ommd(&["-p", "hi"]).code(0);
        let requests = self.stub.requests();
        assert!(!requests.is_empty(), "會話應送出模型請求");
        requests
    }

    fn plugins(&self) -> PathBuf {
        self.s.root.join("home/.ommd/plugins")
    }

    fn registry(&self) -> Option<String> {
        fs::read_to_string(self.plugins().join("registry.json")).ok()
    }

    fn entries(&self) -> Vec<Value> {
        let registry: Value = serde_json::from_str(&self.registry().unwrap()).unwrap();
        registry["plugins"].as_array().unwrap().clone()
    }

    /// `archive/` 下每個來源的目錄。
    fn archives(&self) -> Vec<PathBuf> {
        let Ok(dir) = fs::read_dir(self.plugins().join("archive")) else { return Vec::new() };
        dir.map(|e| e.unwrap().path()).collect()
    }

    /// 沒有殘留的換版暫存目錄與下載檔。
    fn assert_clean(&self, case: &str) {
        let names = |dir: PathBuf| -> Vec<String> {
            let Ok(dir) = fs::read_dir(dir) else { return Vec::new() };
            dir.map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect()
        };
        let staging: Vec<_> = names(self.plugins()).into_iter().filter(|n| n.starts_with(".staging")).collect();
        assert!(staging.is_empty(), "{case}：{staging:?}");
        let zips: Vec<_> = names(self.s.root.join("systmp")).into_iter().filter(|n| n.ends_with(".zip") || n.starts_with(".tmp")).collect();
        assert!(zips.is_empty(), "{case}：{zips:?}");
    }
}

#[test]
fn url_install_reaches_the_next_session() {
    let env = Env::new();
    env.stub.serve("/demo.zip", plugin_zip("demo", "MARK-URL"));
    assert!(!env.session().contains("MARK-URL"), "對照：安裝前沒有這個技能");

    let url = env.stub.url("/demo.zip");
    let run = env.install(&url).code(0);
    assert!(run.stdout.contains("已安裝並啟用"), "{}", run.all());
    assert!(!run.stderr.contains("載入失敗"), "{}", run.stderr);
    env.assert_clean("安裝後");

    env.stub.remove("/demo.zip");
    let request = env.session();
    assert!(request.contains("MARK-URL") && request.contains("demo:demo"), "{request}");
    assert_eq!(env.entries()[0]["name"], url, "登錄名稱維持網址");
}

#[test]
fn local_zip_can_be_deleted_after_install() {
    let env = Env::new();
    let zip = env.zip("demo.zip", &plugin_zip("demo", "MARK-LOCAL"));
    assert!(!env.session().contains("MARK-LOCAL"), "對照：安裝前沒有這個技能");
    env.install("./demo.zip").code(0);
    fs::remove_file(&zip).unwrap();
    let request = env.session();
    assert!(request.contains("MARK-LOCAL"), "{request}");

    let path = PathBuf::from(env.entries()[0]["path"].as_str().unwrap());
    assert!(path.starts_with(env.plugins().join("archive")), "{}", path.display());
    env.assert_clean("安裝後");
}

/// 對照見 [`failures`]：失敗的重裝保留舊版。
#[test]
fn reinstalling_the_same_source_replaces_it() {
    let env = Env::new();
    let url = env.stub.url("/demo.zip");
    let zip = env.zip("local.zip", &plugin_zip("local", "LOCAL-OLD"));
    env.stub.serve("/demo.zip", plugin_zip("demo", "URL-OLD"));
    env.install(&url).code(0);
    env.install(&zip).code(0);
    let request = env.session();
    assert!(request.contains("URL-OLD") && request.contains("LOCAL-OLD"), "{request}");

    env.stub.serve("/demo.zip", plugin_zip("demo", "URL-NEW"));
    env.zip("local.zip", &plugin_zip("local", "LOCAL-NEW"));
    env.install(&url).code(0);
    env.install(&zip).code(0);
    let request = env.session();
    assert!(request.contains("URL-NEW") && request.contains("LOCAL-NEW"), "{request}");
    assert!(!request.contains("URL-OLD") && !request.contains("LOCAL-OLD"), "{request}");
    assert_eq!((env.entries().len(), env.archives().len()), (2, 2));
    env.assert_clean("重裝後");
}

#[test]
fn same_file_name_from_other_sources_does_not_collide() {
    let env = Env::new();
    let one = env.zip("a/demo.zip", &plugin_zip("one", "FROM-A"));
    let two = env.zip("b/demo.zip", &plugin_zip("two", "FROM-B"));
    env.stub.serve("/a/demo.zip", plugin_zip("three", "FROM-URL-A"));
    env.stub.serve("/b/demo.zip", plugin_zip("four", "FROM-URL-B"));
    env.stub.serve("/get.zip?id=1", plugin_zip("five", "FROM-QUERY-1"));
    env.stub.serve("/get.zip?id=2", plugin_zip("six", "FROM-QUERY-2"));
    let urls = ["/a/demo.zip", "/b/demo.zip", "/get.zip?id=1", "/get.zip?id=2"].map(|p| env.stub.url(p));
    for source in [&one, &two].into_iter().chain(&urls) {
        env.install(source).code(0);
    }
    assert_eq!((env.entries().len(), env.archives().len()), (6, 6));
    let request = env.session();
    for mark in ["FROM-A", "FROM-B", "FROM-URL-A", "FROM-URL-B", "FROM-QUERY-1", "FROM-QUERY-2"] {
        assert!(request.contains(mark), "{mark}：{request}");
    }
}

/// 主檔名是 `..` 的 zip 曾把整個外掛根目錄移走。
#[test]
fn odd_file_names_stay_below_the_archive_directory() {
    let env = Env::new();
    env.install(&env.zip("keep.zip", &plugin_zip("keep", "MARK-KEEP"))).code(0);
    let odd = ["...zip", "....zip", "a b;$(x).zip", "外掛.zip"];
    for (i, name) in odd.iter().enumerate() {
        env.install(&env.zip(name, &plugin_zip(&format!("local{i}"), &format!("ODD-LOCAL-{i}-")))).code(0);
    }
    env.stub.serve("/...zip", plugin_zip("dots", "ODD-URL-DOTS"));
    env.stub.serve("/..%2f..%2fup.zip", plugin_zip("up", "ODD-URL-UP"));
    for path in ["/...zip", "/..%2f..%2fup.zip"] {
        env.install(&env.stub.url(path)).code(0);
    }
    let archive = env.plugins().join("archive");
    for entry in env.entries() {
        let path = PathBuf::from(entry["path"].as_str().unwrap());
        let below = path.strip_prefix(&archive).unwrap_or_else(|_| panic!("{}", path.display()));
        assert_eq!(below.components().count(), 2, "{}", path.display());
        let safe = |c: char| c.is_ascii_alphanumeric() || "-_./".contains(c);
        assert!(below.to_str().unwrap().chars().all(safe), "{}", below.display());
    }
    let request = env.session();
    for mark in ["MARK-KEEP", "ODD-LOCAL-0-", "ODD-LOCAL-1-", "ODD-LOCAL-2-", "ODD-LOCAL-3-", "ODD-URL-DOTS", "ODD-URL-UP"] {
        assert!(request.contains(mark), "{mark}：{request}");
    }
}

/// 解壓縮不寫到外掛目錄外；其他項目照常安裝。
#[test]
fn entries_cannot_leave_the_plugin_directory() {
    let env = Env::new();
    fs::create_dir(env.s.root.join("outside")).unwrap();
    let absolute = env.s.path("outside/absolute.txt");
    let skill = "---\nname: tool\ndescription: MARK-SAFE\n---\nbody";
    let zip = zip_of(
        &[
            ("../up.txt", "x"),
            ("../../../../../../outside/up.txt", "x"),
            (&absolute, "x"),
            ("skills/tool/../../../mid.txt", "x"),
            ("inside.txt", "x"),
            ("skills/tool/SKILL.md", skill),
        ],
        &[("link", &env.s.path("outside"))],
    );
    env.install(&env.zip("evil.zip", &zip)).code(0);
    let plugin = PathBuf::from(env.entries()[0]["path"].as_str().unwrap());
    assert!(plugin.join("inside.txt").is_file(), "對照：一般項目有解壓縮");
    assert!(!plugin.join("link").is_symlink(), "不建立符號連結");
    assert_eq!(fs::read_dir(env.s.root.join("outside")).unwrap().count(), 0);
    assert_eq!(fs::read_dir(plugin.parent().unwrap()).unwrap().count(), 1, "同層只有外掛目錄");
    for name in ["up.txt", "mid.txt"] {
        for dir in plugin.ancestors().skip(1).take_while(|d| d.starts_with(&env.s.root)) {
            assert!(!dir.join(name).exists(), "{}", dir.join(name).display());
        }
    }
    assert!(env.session().contains("MARK-SAFE"));
}

/// 網址的帳密與查詢字串只送給伺服器，不出現在輸出、安裝紀錄、目錄名稱與之後的會話。
#[test]
fn url_secrets_are_not_shown_or_stored() {
    let env = Env::new();
    env.stub.serve("/demo.zip?token=t0ken-secret", plugin_zip("demo", "MARK-SECRET-URL"));
    let secret = |path: &str| env.stub.url(path).replace("http://", "http://bobuser7:pa55word@");
    let assert_hidden = |text: &str, case: &str| {
        for banned in ["pa55word", "t0ken-secret", "bobuser7"] {
            assert!(!text.contains(banned), "{case}：不得出現 {banned}\n{text}");
        }
    };
    let good = secret("/demo.zip?token=t0ken-secret");
    for args in [&["plugin", "install", &good][..], &["plugin", "install", "--json", &good], &["plugin", "list", "--verbose"]] {
        let run = env.ommd(args).code(0);
        assert!(run.all().contains("/demo.zip"), "對照：仍顯示網址其餘部分\n{}", run.all());
        assert_hidden(&run.all(), &args[..2].join(" "));
    }
    let heads = env.stub.heads();
    assert!(heads.contains("authorization: basic") && heads.contains("token=t0ken-secret"), "對照：伺服器有收到\n{heads}");

    let missing = env.install(&secret("/missing.zip?token=t0ken-secret")).code(1);
    assert!(missing.stderr.contains("404"), "{}", missing.stderr);
    assert_hidden(&missing.all(), "404");
    let refused = env.install("http://bobuser7:pa55word@127.0.0.1:1/x.zip?token=t0ken-secret").code(1);
    assert!(refused.stderr.contains("PLG_INSTALL_DOWNLOAD"), "{}", refused.stderr);
    assert_hidden(&refused.all(), "連不上");

    assert_hidden(&env.registry().unwrap(), "安裝紀錄");
    assert_hidden(&format!("{:?}", env.entries()[0]["path"]), "安裝目錄");
    assert_eq!(env.entries().len(), 1, "同一網址重裝只有一筆");
    assert!(env.session().contains("MARK-SECRET-URL"));
}

/// install 命令失敗：安裝仍完成，stderr 列出命令，寫法與 `plugin update` 相同。
#[test]
fn failed_install_command_is_listed_on_stderr() {
    let env = Env::new();
    let with = |name: &str, command: &str| {
        let command = serde_json::to_string(command).unwrap();
        zip_of(&[("skills/tool/SKILL.md", &format!("---\nname: {name}\ndescription: MARK-{name}\ninstall: {command}\n---\nbody"))], &[])
    };
    let bad = env.zip("bad.zip", &with("bad", "false d276-marker\u{1b}[31m"));
    let good = env.zip("good.zip", &with("good", "true d276-marker"));

    let run = env.install(&good).code(0);
    assert!(!run.stderr.contains("d276-marker"), "對照：成功的命令不列出\n{}", run.stderr);

    let listed = |run: &Run| {
        let expected = "' 的 install 命令執行失敗或逾時：false d276-marker\\u{1b}[31m";
        run.stderr.lines().any(|l| l.starts_with("Warning: 外掛 '") && l.ends_with(expected))
    };
    let run = env.install(&bad).code(0);
    assert!(listed(&run), "{}", run.stderr);
    assert!(run.stdout.contains("已安裝並啟用") && !run.all().contains('\u{1b}'), "{}", run.all());

    let run = env.ommd(&["plugin", "install", "--json", &bad]).code(0);
    assert!(listed(&run), "{}", run.stderr);
    let report: Value = serde_json::from_str(&run.stdout).unwrap();
    let keys: Vec<_> = report.as_object().unwrap().keys().map(String::as_str).collect();
    let mut sorted = keys.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, ["agents", "commandFailed", "commandPrinted", "commands", "hooks", "mcpServers", "plugin", "source", "version"]);
    assert_eq!((&report["commandFailed"], &report["commandPrinted"]), (&json!(true), &json!(false)));
    assert!(env.session().contains("MARK-bad"), "命令失敗不影響安裝");
}
