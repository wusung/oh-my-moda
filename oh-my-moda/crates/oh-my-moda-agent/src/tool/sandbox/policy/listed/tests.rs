use super::*;
use crate::tool::sandbox::credentials::Reopen;
use crate::tool::sandbox::session::Session;
use oh_my_moda_config::block::FixedDir;
use oh_my_moda_config::link_registry::Expected;
use std::os::unix::fs::symlink;

struct Fixture {
    _temp: tempfile::TempDir,
    base: PathBuf,
    session: Session,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let base = temp.path().canonicalize().unwrap();
        for dir in ["w", "ext", "other"] {
            std::fs::create_dir(base.join(dir)).unwrap();
        }
        Self { _temp: temp, base, session: Session::new() }
    }

    fn at(&self, rel: &str) -> PathBuf {
        self.base.join(rel)
    }

    fn with<T>(&self, additional: &[FixedDir], loading: bool, run: impl FnOnce(&Context) -> T) -> T {
        let cwd = self.at("w");
        let links = Expected::default();
        run(&Context { cwd: &cwd, home: None, tmp: None, additional, other_settings: &[], trusted_allow_write: &[], shell: None, session: &self.session, links: &links, registry: None, loading })
    }

    fn close(&self, rel: &str, loading: bool) -> Listed {
        self.with(&[], loading, |ctx| close(&[(rel.to_string(), self.at(rel))], ctx))
    }
}

fn reason(listed: &Listed) -> Option<&Reason> {
    listed.closed.first().map(|item| &item.reason)
}

#[test]
fn a_closed_path_stays_closed_until_settings_are_loaded_again() {
    let f = Fixture::new();
    symlink("ext", f.at("link")).unwrap();
    let linked = Reason::Link { link: f.at("link"), real: f.at("ext") };
    assert_eq!(reason(&f.close("link", true)), Some(&linked));
    std::fs::remove_file(f.at("link")).unwrap();
    std::fs::create_dir(f.at("link")).unwrap();
    assert_eq!(reason(&f.close("link", false)), Some(&linked));
    let reloaded = f.close("link", true);
    assert!(reloaded.closed.is_empty());
    assert_eq!(reloaded.open, [f.at("link")]);
}

#[test]
fn an_additional_directory_that_moved_is_closed() {
    let f = Fixture::new();
    let dir = |real: &str| [FixedDir { text: "../ext".into(), path: f.at("w/../ext"), real: f.at(real) }];
    assert_eq!(f.with(&dir("ext"), false, |ctx| close(&[], ctx)).open.len(), 1);
    let listed = f.with(&dir("other"), false, |ctx| close(&[], ctx));
    assert_eq!(reason(&listed), Some(&Reason::Moved { real: f.at("ext") }));
}

/// 同一個項目只警告一次；載入設定時、實際位置本來就可寫時不警告。控制字元不原樣輸出。
#[test]
fn warnings_are_recorded_once_per_item() {
    let f = Fixture::new();
    symlink("ext", f.at("a\u{1b}[31m\nb")).unwrap();
    let item = [("a\u{1b}[31m\nb".to_string(), f.at("a\u{1b}[31m\nb"))];
    let warn = |loading, writable: &[PathBuf]| {
        f.with(&[], loading, |ctx| close(&item, ctx).warn(writable, ctx));
        f.session.take_warnings()
    };
    assert!(warn(true, &[]).is_empty() && warn(false, &[f.at("ext")]).is_empty());
    let shown = warn(false, &[f.at("w")]);
    assert_eq!(shown.len(), 1);
    assert!(shown[0].contains("a?[31m?b") && !shown[0].contains(char::is_control), "{shown:?}");
    assert!(shown[0].contains(&f.at("ext").display().to_string()));
    assert!(warn(false, &[f.at("w")]).is_empty());
}

/// 不開放的路徑不得用來開放憑證位置的寫入；無法解析的連讀取也去掉，命令才不會被拒絕。
#[test]
fn closed_paths_do_not_reopen_credentials() {
    let f = Fixture::new();
    symlink("ext", f.at("link")).unwrap();
    symlink("loop", f.at("loop")).unwrap();
    let entry = |rel: &str| Reopen { location: f.at("ext"), path: f.at(rel) };
    let all = vec![entry("link"), entry("loop"), entry("other")];
    let cred = Credentials { reopened: all.clone(), writable: all, ..Default::default() };
    let items = ["link", "loop", "other"].map(|rel| (rel.to_string(), f.at(rel)));
    let left = f.with(&[], false, |ctx| close(&items, ctx).without_closed(&cred));
    assert_eq!(left.writable, [entry("other")]);
    assert_eq!(left.reopened, [entry("link"), entry("other")]);
}
