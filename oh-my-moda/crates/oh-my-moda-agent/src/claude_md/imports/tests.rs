//! REQ-312 的載入規則。設定鍵、權限與實際請求見 cli 的 `sa349_imports`。

use crate::claude_md::load_with_imports;
use oh_my_moda_config::settings::Settings;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

struct Fixture {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Fixture {
    /// `repo` 是專案，`home` 是使用者目錄，`out` 在兩者之外。
    fn new(files: &[(&str, &str)]) -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-imports-").tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        std::fs::create_dir_all(root.join("repo/.git")).unwrap();
        let fixture = Self { _dir: dir, root };
        files.iter().for_each(|(path, text)| fixture.write(path, text));
        fixture
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }

    fn write(&self, rel: &str, text: impl AsRef<[u8]>) {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn load(&self) -> (String, Vec<String>) {
        let out = load_with_imports(&self.path("repo"), &self.path("home"), &Settings::default());
        (out.block.unwrap_or_default(), out.warnings)
    }

    /// 載入的檔案，依注入順序，路徑相對於測試目錄。
    fn files(&self) -> Vec<(String, String)> {
        let out = load_with_imports(&self.path("repo"), &self.path("home"), &Settings::default());
        let relative = |path: &Path| path.strip_prefix(&self.root).unwrap().display().to_string();
        out.files.iter().map(|file| (file.tag.clone(), relative(&file.path))).collect()
    }

    fn names(&self) -> Vec<String> {
        self.files().into_iter().map(|(_, path)| path).collect()
    }
}

/// AC-312-01：原文不變，匯入的檔案另成一個區塊。
#[test]
fn import_becomes_its_own_block() {
    let fx = Fixture::new(&[("repo/AGENTS.md", "X @c1.md\n"), ("repo/c1.md", "ONE\n")]);
    let (parent, child) = (fx.path("repo/AGENTS.md"), fx.path("repo/c1.md"));
    let expected = format!(
        "<!-- project AGENTS.md: {} -->\nX @c1.md\n\n<!-- /project AGENTS.md -->\n\n<!-- project import: {} -->\nONE\n\n<!-- /project import -->",
        parent.display(),
        child.display()
    );
    assert_eq!(fx.load(), (expected, Vec::new()));
}

/// AC-312-03
#[test]
fn relative_paths_start_at_the_importing_file() {
    let fx = Fixture::new(&[("repo/AGENTS.md", "@sub/a.md"), ("repo/sub/a.md", "@b2.md"), ("repo/sub/b2.md", "B"), ("repo/b2.md", "WRONG")]);
    assert_eq!(fx.names(), ["repo/AGENTS.md", "repo/sub/a.md", "repo/sub/b2.md"]);
}

/// AC-312-04
#[test]
fn four_levels_are_loaded() {
    let fx = Fixture::new(&[("repo/AGENTS.md", "@1.md")]);
    (1..=6).for_each(|n| fx.write(&format!("repo/{n}.md"), format!("@{}.md", n + 1)));
    assert_eq!(fx.names(), ["repo/AGENTS.md", "repo/1.md", "repo/2.md", "repo/3.md", "repo/4.md"]);
    assert_eq!(fx.load().1, Vec::<String>::new());
}

/// AC-312-05
#[test]
fn every_file_is_loaded_once() {
    let fx = Fixture::new(&[
        ("repo/AGENTS.md", "@a.md @a.md @link.md"),
        ("repo/a.md", "@b.md"),
        ("repo/b.md", "@a.md @AGENTS.md"),
        ("repo/AGENTS.local.md", "@AGENTS.md @b.md"),
    ]);
    symlink("a.md", fx.path("repo/link.md")).unwrap();
    assert_eq!(fx.names(), ["repo/AGENTS.md", "repo/a.md", "repo/b.md", "repo/AGENTS.local.md"]);
}

/// 指示檔已由較前面的檔案匯入時，不再載入一次。
#[test]
fn an_imported_layer_is_not_loaded_again() {
    let fx = Fixture::new(&[("repo/AGENTS.md", "@AGENTS.local.md"), ("repo/AGENTS.local.md", "LOCAL")]);
    let expected = [("project AGENTS.md", "repo/AGENTS.md"), ("project import", "repo/AGENTS.local.md")];
    assert_eq!(fx.files(), expected.map(|(tag, path)| (tag.to_string(), path.to_string())));
}

/// NFR-312-01：沒有匯入時，兩層指向同一個檔案仍與舊版相同，各載入一次。
#[test]
fn layers_without_imports_are_not_deduplicated() {
    let fx = Fixture::new(&[("repo/AGENTS.md", "SAME")]);
    symlink("AGENTS.md", fx.path("repo/AGENTS.local.md")).unwrap();
    assert_eq!(fx.names(), ["repo/AGENTS.md", "repo/AGENTS.local.md"]);
}

/// AC-312-06
#[test]
fn imports_follow_their_own_layer() {
    let fx = Fixture::new(&[
        ("home/.claude/AGENTS.md", "@u.md"),
        ("home/.claude/u.md", "U"),
        ("repo/AGENTS.md", "@p1.md @p2.md"),
        ("repo/p1.md", "@p3.md"),
        ("repo/p2.md", "P2"),
        ("repo/p3.md", "P3"),
        ("repo/AGENTS.local.md", "@l.md"),
        ("repo/l.md", "L"),
    ]);
    let expected = [
        ("user AGENTS.md", "home/.claude/AGENTS.md"),
        ("user import", "home/.claude/u.md"),
        ("project AGENTS.md", "repo/AGENTS.md"),
        ("project import", "repo/p1.md"),
        ("project import", "repo/p3.md"),
        ("project import", "repo/p2.md"),
        ("local AGENTS.local.md", "repo/AGENTS.local.md"),
        ("local import", "repo/l.md"),
    ];
    assert_eq!(fx.files(), expected.map(|(tag, path)| (tag.to_string(), path.to_string())));
}

/// AC-312-08
#[test]
fn only_text_files_are_loaded() {
    let loaded = ["a.json", "a.toml", "a.rs", "a.sh", "a.log", "a.env", "a.unknown", "Makefile", "LICENSE"];
    let skipped = ["b.png", "b.PDF", "b.svg", "b.docx", "b.ipynb"];
    let fx = Fixture::new(&[]);
    loaded.iter().chain(&skipped).for_each(|name| fx.write(&format!("repo/{name}"), "TEXT"));
    fx.write("repo/nul.txt", b"a\0b");
    fx.write("repo/latin.txt", b"\xff\xfe");
    std::fs::create_dir(fx.path("repo/dir")).unwrap();
    let fifo = std::ffi::CString::new(fx.path("repo/fifo").to_str().unwrap()).unwrap();
    // SAFETY: fifo 是有效的 C 字串。
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    let all: Vec<String> = loaded.iter().chain(&skipped).chain(&["nul.txt", "latin.txt", "dir", "fifo", "none.md"]).map(|n| format!("@{n}")).collect();
    fx.write("repo/AGENTS.md", all.join(" "));
    let names = fx.names();
    assert_eq!(names[1..], loaded.map(|name| format!("repo/{name}")));
    assert_eq!(fx.load().1, Vec::<String>::new(), "這些情況都不警告");
}

#[test]
fn size_limit_is_four_mebibytes() {
    let fx = Fixture::new(&[("repo/AGENTS.md", "@fits.txt @big.txt")]);
    fx.write("repo/fits.txt", vec![b'x'; 4 << 20]);
    fx.write("repo/big.txt", vec![b'x'; (4 << 20) + 1]);
    assert_eq!(fx.names(), ["repo/AGENTS.md", "repo/fits.txt"]);
    let warnings = fx.load().1;
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("repo/big.txt") && warnings[0].contains("larger than 4 MiB"), "{warnings:?}");
}

#[test]
fn frontmatter_of_imported_markdown_is_removed() {
    let fx = Fixture::new(&[
        ("repo/AGENTS.md", "---\nkeep: PARENT\n---\n@a.md @b.md @c.yaml"),
        ("repo/a.md", "---\npaths: SECRETPATHS\n---\nBODY-A"),
        ("repo/b.md", "---\nUNCLOSED"),
        ("repo/c.yaml", "---\nYAML-ONE\n---\nYAML-TWO"),
    ]);
    let (block, _) = fx.load();
    for kept in ["PARENT", "BODY-A", "UNCLOSED", "YAML-ONE", "YAML-TWO"] {
        assert!(block.contains(kept), "{kept}：{block}");
    }
    assert!(!block.contains("SECRETPATHS"), "{block}");
}

/// AC-312-10：專案層的外部匯入不載入並警告；使用者層照常載入。
#[test]
fn external_imports_need_the_user_layer() {
    let imports = "@~/ext.md @../out/x.md @inside-link.md";
    for (layer, loaded) in [("repo/AGENTS.md", false), ("repo/AGENTS.local.md", false), ("home/.claude/AGENTS.md", true)] {
        let fx = Fixture::new(&[(layer, imports), ("home/ext.md", "EXT-BODY"), ("out/x.md", "OUT-BODY"), ("out/y.md", "LINKED-BODY")]);
        let dir = fx.path(layer).parent().unwrap().to_path_buf();
        fx.write("home/out/x.md", "OUT-BODY");
        symlink(fx.path("out/y.md"), dir.join("inside-link.md")).unwrap();
        let (block, warnings) = fx.load();
        for text in ["EXT-BODY", "OUT-BODY", "LINKED-BODY"] {
            assert_eq!(block.contains(text), loaded, "{layer} {text}：{block}");
        }
        assert_eq!(warnings.len(), if loaded { 0 } else { 3 }, "{warnings:?}");
        for warning in &warnings {
            assert!(warning.contains("outside the project") && warning.contains("trustedExternalRules"), "{warning}");
            assert!(!["EXT-BODY", "OUT-BODY", "LINKED-BODY"].iter().any(|text| warning.contains(text)), "警告不得含內容：{warning}");
        }
    }
}

/// 專案外不存在的路徑不警告。
#[test]
fn missing_files_are_silent() {
    let fx = Fixture::new(&[("repo/AGENTS.md", "@nobody @../nowhere.md @c1.md/x")]);
    fx.write("repo/AGENTS.local.md", format!("@{}", "n".repeat(5000)));
    fx.write("repo/c1.md", "x");
    assert_eq!(fx.names(), ["repo/AGENTS.md", "repo/AGENTS.local.md"]);
    assert_eq!(fx.load().1, Vec::<String>::new());
}

#[test]
fn network_paths_are_refused_even_for_the_user_layer() {
    let fx = Fixture::new(&[("home/.claude/AGENTS.md", "@/net/host/x.md")]);
    let warnings = fx.load().1;
    assert!(warnings.len() == 1 && warnings[0].contains("network paths are never loaded"), "{warnings:?}");
}

/// 權限設定損毀時不知道有哪些 deny。
#[test]
fn broken_permission_settings_disable_imports() {
    let fx = Fixture::new(&[("repo/AGENTS.md", "X @c1.md"), ("repo/c1.md", "ONE-BODY")]);
    let settings = Settings { permissions_fail_closed: true, ..Settings::default() };
    let out = load_with_imports(&fx.path("repo"), &fx.path("home"), &settings);
    let block = out.block.unwrap();
    assert!(block.contains("X @c1.md") && !block.contains("ONE-BODY"), "{block}");
}
