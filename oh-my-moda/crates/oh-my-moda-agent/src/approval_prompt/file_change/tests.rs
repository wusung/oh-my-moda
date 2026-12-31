use super::*;
use crate::approval_prompt::{question, Request, Screen};
use serde_json::json;
use std::path::PathBuf;
use std::time::Duration;

const WIDE: Screen = Screen { width: 200, height: 40 };

struct Dir(tempfile::TempDir);

impl Dir {
    fn new() -> Self {
        Self(tempfile::Builder::new().prefix("ommd-file-change-").tempdir().unwrap())
    }

    fn with(content: impl AsRef<[u8]>) -> Self {
        let dir = Self::new();
        std::fs::write(dir.file(), content).unwrap();
        dir
    }

    fn path(&self, name: &str) -> PathBuf {
        self.0.path().canonicalize().unwrap().join(name)
    }

    fn file(&self) -> PathBuf {
        self.path("f")
    }

    /// 標題之後、問題行之前的內容。
    fn ask(&self, tool: &str, args: Value, screen: Screen) -> Vec<String> {
        let shown = self.ask_all(tool, args, screen);
        shown[1..shown.len() - 1].to_vec()
    }

    fn ask_all(&self, tool: &str, mut args: Value, screen: Screen) -> Vec<String> {
        if args.get("path").is_none() {
            args["path"] = json!(self.file());
        }
        ask(tool, &args, screen)
    }

    fn write(&self, content: &str) -> Vec<String> {
        self.ask("write", json!({"content": content}), WIDE)
    }

    fn edit(&self, old: &str, new: &str) -> Vec<String> {
        self.ask("edit", json!({"old_string": old, "new_string": new}), WIDE)
    }
}

fn ask(tool: &str, args: &Value, screen: Screen) -> Vec<String> {
    let change = FileChange::read(tool, args);
    let request = Request { tool, args, about: "", reason: "why", change: change.as_ref() };
    question("L: ", &request, screen).trim_start_matches('\n').split('\n').map(str::to_string).collect()
}

fn numbered(n: usize) -> String {
    (1..=n).map(|i| format!("line {i}\n")).collect()
}

const FALLBACK: [&str; 3] = ["    change cannot be shown as a diff", "    old_string: OLD", "    new_string: NEW"];
const UNREADABLE: [&str; 2] = ["    existing file cannot be shown", "    1 + NEW"];

#[test]
fn title_tells_a_new_file_from_an_existing_one() {
    let dir = Dir::new();
    let title = |dir: &Dir| dir.ask_all("write", json!({"content": "x\n"}), WIDE)[0].clone();
    assert_eq!(title(&dir), format!("L: Create file: {}: why", dir.file().display()));
    std::fs::write(dir.file(), "").unwrap();
    assert_eq!(title(&dir), format!("L: Overwrite file: {}: why", dir.file().display()));
}

#[test]
fn empty_and_unchanged_content_is_stated() {
    assert_eq!(Dir::new().write(""), ["    (empty)"]);
    assert_eq!(Dir::with("").write("a\n"), ["    existing file: (empty)", "    1 + a"]);
    assert_eq!(Dir::with("a\n").write(""), ["    new content: (empty)", "    1 - a"]);
    assert_eq!(Dir::with("a\n").write("a\n"), ["    (no changes)"]);
    assert_eq!(Dir::with("").write(""), ["    (no changes)"]);
    // 兩字串相同現在視為沒有變更，回錯誤而顯示兩個字串（rule 4）。
    assert_eq!(
        Dir::with("a\n").edit("a", "a"),
        ["    change cannot be shown as a diff", "    old_string: a", "    new_string: a"]
    );
    // 內容寫著同樣的文字時，仍有行號。
    assert_eq!(Dir::new().write("(empty)\n"), ["    1 + (empty)"]);
}

#[test]
fn invisible_differences_can_be_seen() {
    const END: &str = r"    \ No newline at end of file";
    assert_eq!(Dir::with("a\n").write("a"), ["    1 - a", "    1 + a", END]);
    assert_eq!(Dir::with("a").write("a\n"), ["    1 - a", END, "    1 + a"]);
    assert_eq!(Dir::with("a\n").write("a\r\n"), ["    1 - a", r"    1 + a\x0d"]);
    assert_eq!(Dir::with("\u{feff}a\n").write("a\n"), [r"    1 - \u{feff}a", "    1 + a"]);
    // 內容本身寫著這句話時，前面有行號。
    assert_eq!(Dir::new().write("\\ No newline at end of file\n"), [r"    1 + \ No newline at end of file"]);
}

#[test]
fn separate_changes_keep_their_own_context() {
    let old = numbered(30);
    let new = old.replace("line 5\n", "FIVE\n").replace("line 13\n", "").replace("line 20\n", "line 20\nadded\n");
    assert_eq!(Dir::with(&old).write(&new), [
        "    2    line 2",
        "    3    line 3",
        "    4    line 4",
        "    5  - line 5",
        "    5  + FIVE",
        "    6    line 6",
        "    7    line 7",
        "    8    line 8",
        "    ⋯ 1 unchanged lines ⋯",
        "    10   line 10",
        "    11   line 11",
        "    12   line 12",
        "    13 - line 13",
        "    13   line 14",
        "    14   line 15",
        "    15   line 16",
        "    ⋯ 1 unchanged lines ⋯",
        "    17   line 18",
        "    18   line 19",
        "    19   line 20",
        "    20 + added",
        "    21   line 21",
        "    22   line 22",
        "    23   line 23",
    ]);
}

/// 前後文相連時不加分隔行，也不重複顯示。
#[test]
fn nearby_changes_share_context() {
    let new = numbered(9).replace("line 1\n", "A\n").replace("line 8\n", "B\n");
    let shown = Dir::with(numbered(9)).write(&new);
    assert_eq!(shown, [
        "    1 - line 1", "    1 + A", "    2   line 2", "    3   line 3", "    4   line 4", "    5   line 5",
        "    6   line 6", "    7   line 7", "    8 - line 8", "    8 + B", "    9   line 9",
    ]);
}

/// C2：顯示的新內容就是工具實際寫入的內容，包括 BOM 與其他行的換行。
#[tokio::test]
async fn edit_shows_what_the_tool_writes() {
    use crate::tool::Tool;
    for before in [&b"\xef\xbb\xbfa\r\nb\nOLD\rc\r\n"[..], b"OLD\rx\n", b"\xff\xfeOLD\n", b"a\nOLD"] {
        let dir = Dir::with(before);
        let shown = dir.edit("OLD", "NEW\r\nNEW2");
        let args = json!({"path": dir.file(), "old_string": "OLD", "new_string": "NEW\r\nNEW2"});
        edit::EditTool::new().invoke(args).await.unwrap();
        let mut after = std::fs::read(dir.file()).unwrap();
        if after.starts_with(b"\xff\xfe") {
            after.splice(..2, *b"\xef\xbb\xbf");
        }
        let after = String::from_utf8(after).unwrap();
        // 這些檔案都很短，前後文涵蓋所有行。
        let kept = shown.iter().filter(|l| !l.starts_with(r"    \") && l.as_bytes()[6] != b'-').map(|l| &l[8..]);
        let expected = after.lines_with_cr();
        assert_eq!(kept.collect::<Vec<_>>(), expected, "{before:?}: {shown:?}");
    }
}

trait LinesWithCr {
    fn lines_with_cr(&self) -> Vec<String>;
}

impl LinesWithCr for String {
    /// 每行的可見寫法；`str::lines` 會去掉 `\r`，不能用。
    fn lines_with_cr(&self) -> Vec<String> {
        self.split_terminator('\n').map(|l| l.replace('\r', r"\x0d").replace('\u{feff}', r"\u{feff}")).collect()
    }
}

/// C4：`edit` 算不出結果。
#[test]
fn edit_without_a_result_shows_both_strings() {
    assert_eq!(Dir::new().edit("OLD", "NEW"), FALLBACK);
    assert_eq!(Dir::with("x").edit("OLD", "NEW"), FALLBACK);
    assert_eq!(Dir::with("OLD OLD").edit("OLD", "NEW"), FALLBACK);
    assert_eq!(Dir::with(b"OLD\xff").edit("OLD", "NEW"), FALLBACK);
    assert_eq!(Dir::with("x").edit("", ""), [FALLBACK[0], "    old_string: (empty)", "    new_string: (empty)"]);
}

/// C4：`write` 的既有檔案無法顯示。
#[test]
fn write_over_an_unreadable_file_shows_the_new_content() {
    assert_eq!(Dir::with(b"\xff\x00").write("NEW\n"), UNREADABLE);
    let dir = Dir::new();
    std::fs::create_dir(dir.file()).unwrap();
    assert_eq!(dir.write("NEW\n"), UNREADABLE);
    assert_eq!(dir.write(""), [UNREADABLE[0], "    (empty)"]);
    assert_eq!(dir.edit("OLD", "NEW"), FALLBACK);
}

#[test]
fn size_limit_for_the_existing_file() {
    let dir = Dir::new();
    let file = File::create(dir.file()).unwrap();
    file.set_len(MAX_EXISTING + 1).unwrap();
    assert_eq!(dir.write("NEW\n"), UNREADABLE);
    assert!(read_regular(&dir.file(), MAX_EXISTING).is_err());
    file.set_len(MAX_EXISTING).unwrap();
    assert_eq!(read_regular(&dir.file(), MAX_EXISTING).unwrap().len() as u64, MAX_EXISTING);
}

#[cfg(unix)]
#[test]
fn file_without_read_permission_cannot_be_shown() {
    use std::os::unix::fs::PermissionsExt;
    let dir = Dir::with("OLD");
    std::fs::set_permissions(dir.file(), std::fs::Permissions::from_mode(0)).unwrap();
    if File::open(dir.file()).is_ok() {
        return; // root 不受權限限制
    }
    assert_eq!(dir.write("NEW\n"), UNREADABLE);
    assert_eq!(dir.edit("OLD", "NEW"), FALLBACK);
}

/// FIFO 與裝置：不開檔，因此不會一直等待。
#[cfg(unix)]
#[test]
fn special_files_do_not_block() {
    let dir = Dir::new();
    assert!(std::process::Command::new("mkfifo").arg(dir.file()).status().unwrap().success());
    let (done, wait) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let device = json!({"path": "/dev/zero", "content": "NEW\n"});
        let shown = (dir.write("NEW\n"), dir.edit("OLD", "NEW"), dir.ask("write", device, WIDE));
        done.send(shown).unwrap();
    });
    let (write, edit, device) = wait.recv_timeout(Duration::from_secs(20)).expect("讀取特殊檔案時卡住");
    assert_eq!(write, UNREADABLE);
    assert_eq!(edit, FALLBACK);
    assert_eq!(device, UNREADABLE);
}

/// C5：連結本身、懸空連結與上層目錄的連結。
#[cfg(unix)]
#[test]
fn symbolic_links_show_the_real_path() {
    use std::os::unix::fs::symlink;
    let dir = Dir::with("a\n");
    std::fs::create_dir(dir.path("real")).unwrap();
    symlink("f", dir.path("link")).unwrap();
    symlink("missing", dir.path("dangling")).unwrap();
    symlink("real", dir.path("sub")).unwrap();
    symlink("loop", dir.path("loop")).unwrap();
    for (name, action, real) in [
        ("link", "Overwrite", dir.file()),
        ("dangling", "Create", dir.path("missing")),
        ("sub/n", "Create", dir.path("real/n")),
        ("loop", "Overwrite", PathBuf::from("(cannot be resolved)")),
    ] {
        let shown = dir.ask_all("write", json!({"path": dir.path(name), "content": "b\n"}), WIDE);
        assert!(shown[0].starts_with(&format!("L: {action} file: ")), "{name}: {shown:?}");
        assert_eq!(shown[1], format!("    links to: {}", real.display()), "{name}");
    }
}

#[test]
fn missing_or_wrong_parameters_are_listed() {
    let dir = Dir::with("a");
    assert_eq!(dir.ask("write", json!({"path": "p", "content": 5}), WIDE), ["    content: 5", "    path: p"]);
    assert_eq!(dir.ask("write", json!({"path": 1, "content": "x"}), WIDE), ["    content: x", "    path: 1"]);
    assert_eq!(dir.ask("edit", json!({"path": "p", "old_string": "a"}), WIDE), ["    old_string: a", "    path: p"]);
    assert_eq!(ask("write", &json!({}), WIDE)[..2], ["L: Write to file: why", "    (no parameters)"]);
}

#[test]
fn unknown_parameters_are_shown() {
    let shown = Dir::new().ask("write", json!({"content": "x\n", "mode": 755, "1 + y": "a\n1 + z"}), WIDE);
    assert_eq!(shown, [r#"    "1 + y": a"#, "      1 + z", "    mode: 755", "    1 + x"]);
}

/// C3：折行的續行比內容欄深，且行號欄永遠是空白。
#[test]
fn folded_lines_stay_out_of_the_number_column() {
    let line = format!("{}9 + fake", " ".repeat(20));
    let shown = Dir::new().ask("write", json!({"content": format!("{line}\n")}), Screen { width: 20, height: 400 });
    let rows: Vec<_> = shown.iter().skip_while(|l| !l.starts_with("    1 + ")).collect();
    assert!(rows.len() > 1 && rows[1..].iter().all(|l| l.starts_with(&" ".repeat(10))), "{shown:?}");
}

/// 差異整份計算省略；N 是列數，M 是原文字元數。
#[test]
fn long_differences_are_shortened_as_a_whole() {
    let old: String = (0..600).map(|_| "o\n").collect();
    let new: String = (0..600).map(|_| "nn\n").collect();
    let shown = Dir::with(old).write(&new);
    // 第 501～700 列：100 行舊內容與 100 行新內容。
    assert_eq!(shown[499..502], ["    500 - o", "  … 200 lines (500 characters) not shown …", "    101 + nn"]);
    assert_eq!(shown.last().unwrap(), "Not all content is shown — deny unless expected.");
}

/// 這個執行緒用掉的 CPU 時間；不受機器負載與同時執行的其他測試影響。
/// 只在 Linux 量測；其他平台回 `None`，測試只檢查內容。
fn cpu_time() -> Option<Duration> {
    #[cfg(target_os = "linux")]
    {
        let mut now = libc::timespec { tv_sec: 0, tv_nsec: 0 };
        // SAFETY: clock_gettime 只寫入 `now`。
        assert_eq!(unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut now) }, 0);
        Some(Duration::new(now.tv_sec as u64, now.tv_nsec as u32))
    }
    #[cfg(not(target_os = "linux"))]
    None
}

/// 把 `count` 行全部換掉的提示，以及產生它的 CPU 時間（多次中的最小值）。
/// 讀檔、比較與排版都在呼叫端的執行緒內完成，所以量這個執行緒就夠。
fn replace_all_lines(count: usize) -> (Vec<String>, Option<Duration>) {
    let text = |tag: &str| (0..count).map(|i| format!("{tag} {i} some ordinary source code text on this line\n")).collect::<String>();
    let dir = Dir::with(text("old"));
    let args = json!({"path": dir.file(), "content": text("new")});
    let run = || {
        let start = cpu_time();
        let shown = ask("write", &args, WIDE);
        (shown, cpu_time().zip(start).map(|(end, start)| end - start))
    };
    (0..5).map(|_| run()).min_by_key(|(_, took)| *took).unwrap()
}

/// FIFO 與一般 notebook 用同一份帶 edit_mode/cell_type/new_source 的參數：一般 notebook → Some，FIFO → None（不會在核准前阻塞讀取）。
#[cfg(unix)]
#[test]
fn a_fifo_notebook_is_not_read() {
    use std::ffi::CString;
    let dir = Dir::new();
    let base = json!({"notebook_path": "placeholder.ipynb", "edit_mode": "insert", "cell_type": "code", "new_source": "x"});

    // 一般 notebook → Some
    let nb = dir.path("a.ipynb");
    std::fs::write(&nb, r#"{"cells":[],"metadata":{},"nbformat":4,"nbformat_minor":5}"#).unwrap();
    let mut a = base.clone();
    a.as_object_mut().unwrap().insert("notebook_path".to_string(), json!(nb.to_str().unwrap()));
    assert!(FileChange::read("NotebookEdit", &a).is_some(), "ordinary notebook must be readable");

    // FIFO → None（不會在核准前阻塞讀取）
    let fifo = dir.path("b.ipynb");
    let cpath = CString::new(fifo.to_str().unwrap()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(cpath.as_ptr(), 0o644) }, 0, "mkfifo");
    let mut f = base.clone();
    f.as_object_mut().unwrap().insert("notebook_path".to_string(), json!(fifo.to_str().unwrap()));
    assert!(FileChange::read("NotebookEdit", &f).is_none(), "FIFO must not block");
}

/// C6／NFR-307-01：5,000 行不超過 1 秒，且時間不隨行數的平方成長。
#[test]
fn replacing_five_thousand_lines_takes_less_than_a_second() {
    // 行數變 5 倍。實測比例 0.9～2.2；把差異計算改成平方級時約 22。
    const MAX_GROWTH: f64 = 8.0;
    let (_, small) = replace_all_lines(1000);
    let (shown, large) = replace_all_lines(5000);
    assert!(shown.iter().any(|l| l.starts_with("  … 9000 lines ")), "{}", shown.len());
    let (Some(small), Some(large)) = (small, large) else { return };
    let growth = large.as_secs_f64() / small.as_secs_f64();
    println!("1000 行 {small:?}，5000 行 {large:?}，比例 {growth:.2}");
    assert!(growth < MAX_GROWTH, "{small:?} -> {large:?}：{growth:.2} 倍");
    assert!(large < Duration::from_secs(1), "{large:?}");
}
