//! 規則檔的探索與載入。信任、設定層與實際請求見 cli 的 `sa182_rules`。

use super::*;
use oh_my_moda_config::claude_md_excludes::ClaudeMdExcludes;
use oh_my_moda_config::settings::Settings;
use std::os::unix::fs::symlink;

struct Fixture {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Fixture {
    /// `repo` 是專案，`home` 是使用者目錄，`out` 在兩者之外。
    fn new(files: &[(&str, &str)]) -> Self {
        let dir = tempfile::Builder::new().prefix("ommd-rules-").tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let fixture = Self { _dir: dir, root };
        ["repo/.claude/rules", "home/.claude/rules", "out"].iter().for_each(|d| std::fs::create_dir_all(fixture.path(d)).unwrap());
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

    fn link(&self, target: &str, rel: &str) {
        symlink(self.path(target), self.path(rel)).unwrap();
    }

    fn load(&self) -> ClaudeMdInjection {
        let (repo, home) = (self.path("repo"), self.path("home"));
        let settings = Settings::default();
        let mut importer = Importer::new(&settings, &repo, &home);
        let mut out = ClaudeMdInjection { block: Some("AGENTS".into()), ..Default::default() };
        let user = Source { class: "user", dir: home.join(".claude/rules"), base: &repo, inside: None };
        let project = Source { class: "project", dir: repo.join(".claude/rules"), base: &repo, inside: Some(&repo) };
        let excludes = ClaudeMdExcludes::default();
        for source in [user, project] {
            load(&source, &mut importer, &mut out, &excludes);
        }
        out
    }

    fn names<'a>(&self, paths: impl IntoIterator<Item = &'a PathBuf>) -> Vec<String> {
        paths.into_iter().map(|path| path.strip_prefix(&self.root).unwrap().display().to_string()).collect()
    }

    /// （啟動載入的檔案, 有 `paths` 的規則）
    fn loaded(&self) -> (Vec<String>, Vec<String>) {
        let out = self.load();
        (self.names(out.files.iter().map(|f| &f.path)), self.names(out.scoped.iter().map(|r| &r.path)))
    }
}

const SCOPED: &str = "---\npaths: \"src/*.rs\"\n---\nSCOPED\n";

#[test]
fn unconditional_rules_follow_the_instruction_files() {
    let fx = Fixture::new(&[
        ("repo/.claude/rules/b.md", "B\n"),
        ("repo/.claude/rules/a/deep.md", "---\ndescription: x\n---\nDEEP\n"),
        ("repo/.claude/rules/note.txt", "TXT"),
        ("repo/.claude/rules/s.md", SCOPED),
        ("home/.claude/rules/u.md", "U\n"),
    ]);
    let block = |tag: &str, rel: &str, text: &str| format!("<!-- {tag}: {} -->\n{text}\n<!-- /{tag} -->", fx.path(rel).display());
    let expected = [
        "AGENTS".to_string(),
        block("user rule", "home/.claude/rules/u.md", "U\n"),
        block("project rule", "repo/.claude/rules/a/deep.md", "DEEP\n"),
        block("project rule", "repo/.claude/rules/b.md", "B\n"),
    ];
    let out = fx.load();
    assert_eq!(out.block.unwrap(), expected.join("\n\n"));
    assert_eq!((fx.names(out.scoped.iter().map(|r| &r.path)), out.warnings), (vec!["repo/.claude/rules/s.md".into()], vec![]));
}

/// 起點：專案規則為專案根目錄，使用者規則為工作目錄。
#[test]
fn scoped_rules_apply_below_their_base() {
    let fx = Fixture::new(&[("repo/.claude/rules/s.md", SCOPED), ("home/.claude/rules/s.md", SCOPED), ("repo/src/x.rs", "x")]);
    fx.link("repo/src", "repo/alias");
    fx.link("repo", "out/repo");
    let out = fx.load();
    assert_eq!(out.scoped.len(), 2);
    for rule in &out.scoped {
        let applies = |rel: &str| rule.applies(&fx.path(rel), fx.path(rel).canonicalize().ok().as_deref());
        assert!(applies("repo/src/x.rs") && applies("repo/src/new.rs") && applies("repo/alias/x.rs"));
        assert!(!applies("repo/lib/x.rs") && !applies("out/src/x.rs") && !applies("out/repo/src/x.rs"));
        assert!(rule.text.starts_with(&rule.head) && rule.head.contains(&rule.path.display().to_string()), "{}", rule.head);
        assert!(rule.text.contains("SCOPED") && !rule.text.contains("paths:"), "{}", rule.text);
    }
}

/// AC-182-11：專案的連結只能留在專案內；使用者的連結不限。
#[test]
fn links_leaving_the_project_are_not_followed() {
    let fx = Fixture::new(&[
        ("repo/shared/in.md", "IN"),
        ("repo/shared/v1.2/d.md", "DIR"),
        ("out/x.md", "OUT"),
        ("out/s.md", SCOPED),
        ("out/team/t.md", "TEAM"),
    ]);
    fx.link("repo/shared/in.md", "repo/.claude/rules/in.md");
    fx.link("repo/shared/v1.2", "repo/.claude/rules/v1.2");
    fx.link("repo/.claude/rules", "repo/.claude/rules/loop");
    fx.link("repo/gone.md", "repo/.claude/rules/gone.md");
    for class in ["repo", "home"] {
        fx.link("out/x.md", &format!("{class}/.claude/rules/x.md"));
        fx.link("out/s.md", &format!("{class}/.claude/rules/s.md"));
        fx.link("out/team", &format!("{class}/.claude/rules/team"));
    }
    symlink("/net/host/n.md", fx.path("home/.claude/rules/n.md")).unwrap();
    let (launch, scoped) = fx.loaded();
    let user = ["home/.claude/rules/team/t.md", "home/.claude/rules/x.md"];
    let project = ["repo/.claude/rules/in.md", "repo/.claude/rules/v1.2/d.md"];
    assert_eq!(launch, [user, project].concat());
    assert_eq!(scoped, ["home/.claude/rules/s.md"]);
}

/// 整個規則目錄是指向專案外的連結時也不載入。
#[test]
fn a_linked_rules_directory_must_stay_inside() {
    for (target, expected) in [("out/rules", vec![]), ("repo/shared", vec!["repo/.claude/rules/r.md"])] {
        let fx = Fixture::new(&[("out/rules/r.md", "R"), ("repo/shared/r.md", "R")]);
        std::fs::remove_dir(fx.path("repo/.claude/rules")).unwrap();
        fx.link(target, "repo/.claude/rules");
        assert_eq!(fx.loaded().0, expected, "{target}");
    }
}

/// 同一個檔案只載入一次；讀不到的檔案警告一行，其他照常。
#[test]
fn duplicates_and_unreadable_files() {
    let fx = Fixture::new(&[("repo/.claude/rules/a.md", "A"), ("repo/.claude/rules/z.md", "Z")]);
    fx.link("repo/.claude/rules/a.md", "repo/.claude/rules/b.md");
    fx.write("repo/.claude/rules/bad.md", b"SECRET \xff");
    let out = fx.load();
    assert_eq!(fx.names(out.files.iter().map(|f| &f.path)), ["repo/.claude/rules/a.md", "repo/.claude/rules/z.md"]);
    assert_eq!(out.warnings.len(), 1, "{:?}", out.warnings);
    assert!(out.warnings[0].contains("bad.md") && !out.warnings[0].contains("SECRET"), "{:?}", out.warnings);
}

/// AC-312-07：規則可以匯入其他檔案；有 `paths` 的規則把匯入內容留到生效時。
#[test]
fn rules_expand_imports() {
    let fx = Fixture::new(&[
        ("repo/.claude/rules/a.md", "A @../../one.md"),
        ("repo/.claude/rules/s.md", &format!("{SCOPED}@../../two.md @../../../out/x.md")),
        ("repo/one.md", "ONE"),
        ("repo/two.md", "TWO"),
        ("out/x.md", "OUT"),
    ]);
    let out = fx.load();
    let block = out.block.unwrap();
    assert!(block.contains("ONE") && !block.contains("TWO"), "{block}");
    assert_eq!(fx.names(out.files.iter().map(|f| &f.path)), ["repo/.claude/rules/a.md", "repo/one.md"]);
    let text = &out.scoped[0].text;
    assert!(text.contains("<!-- project import: ") && text.contains("TWO") && !text.contains("OUT"), "{text}");
    assert_eq!(out.warnings.len(), 1, "{:?}", out.warnings);
}
