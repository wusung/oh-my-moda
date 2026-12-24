//! 以真正的 shell 執行大量隨機命令，只回報 `mm` 有沒有執行（D-225 修正輪 5）。
//!
//! 只在暫存目錄執行：`HOME` 隔離，`PATH` 只有替身 `mm`，限制 CPU 時間、檔案大小與行程數。
//! 有 bwrap 時另外沒有網路，而且只有暫存目錄可寫。`mm` 寫到描述子 9；讀到結尾才表示背景的命令也結束了。

use std::io::{BufRead, BufReader};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::time::Duration;

/// 逐一執行標準輸入中以 NUL 分隔的命令，各印一行。`X` 輪流是有值與未設定：`${X:-…}` 與 `${X#…}` 執行的部分不同。
const DRIVER: &str = r#"i=$1; shift
while IFS= read -r -d '' c; do
  if ((i & 1)); then export X=zz; else unset X; fi
  r=$(ulimit -c 0 -t 2 -f 200; exec "$@" -c "$c" 9>&1 >/dev/null 2>&1 </dev/null)
  echo "${r:+ran}"
  i=$((i + 1))
done"#;
/// 一個命令最多執行多久；超過時算沒有執行，從下一個繼續。
const LIMIT: Duration = Duration::from_secs(10);

pub(super) struct Batch {
    dir: tempfile::TempDir,
    pub isolated: bool,
}

impl Batch {
    pub fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        for name in ["bin", "home", "work"] {
            std::fs::create_dir(dir.path().join(name)).unwrap();
        }
        let mark = dir.path().join("bin/mm");
        std::fs::write(&mark, "#!/bin/sh\necho 1 >&9\n").unwrap();
        std::fs::set_permissions(&mark, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut batch = Self { dir, isolated: true };
        batch.isolated = batch.run(&["/bin/bash", "--norc"], &["mm".to_string()]) == [true];
        if !batch.isolated {
            println!("沒有可用的 bwrap：略過含函式定義的命令");
        }
        batch
    }

    fn command(&self) -> Command {
        let root = self.dir.path();
        let mut cmd = if self.isolated {
            let mut cmd = Command::new("/usr/bin/bwrap");
            cmd.args(["--ro-bind", "/usr", "/usr", "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64"]);
            cmd.args(["--dev", "/dev", "--proc", "/proc", "--unshare-all", "--die-with-parent", "--new-session", "--bind"]);
            cmd.args([root, root]).arg("--chdir").arg(root.join("work")).args(["/bin/bash", "--noprofile", "--norc", "-c"]);
            // 獨立的使用者命名空間中，行程數只計算沙箱內的
            cmd.arg(format!("ulimit -u 200\n{DRIVER}"));
            cmd
        } else {
            let mut cmd = Command::new("/bin/bash");
            cmd.args(["--noprofile", "--norc", "-c", DRIVER]).current_dir(root.join("work"));
            cmd
        };
        cmd.env_clear().env("PATH", root.join("bin")).env("HOME", root.join("home")).env("SHLVL", "1");
        cmd
    }

    /// 各個命令執行時 `mm` 有沒有執行；`shell` 是程式與選項。
    pub fn run(&self, shell: &[&str], commands: &[String]) -> Vec<bool> {
        let mut out = Vec::with_capacity(commands.len());
        while out.len() < commands.len() {
            let input = self.dir.path().join("input");
            std::fs::write(&input, commands[out.len()..].iter().map(|c| format!("{c}\0")).collect::<String>()).unwrap();
            let mut cmd = self.command();
            cmd.arg("driver").arg(out.len().to_string()).args(shell).stdin(std::fs::File::open(&input).unwrap());
            let Ok(mut child) = cmd.stdout(Stdio::piped()).stderr(Stdio::null()).process_group(0).spawn() else { return out };
            let stdout = BufReader::new(child.stdout.take().unwrap());
            let (send, receive) = channel();
            std::thread::spawn(move || stdout.lines().map_while(Result::ok).all(|line| send.send(line == "ran").is_ok()));
            let before = out.len();
            while let Ok(ran) = receive.recv_timeout(LIMIT) {
                out.push(ran);
            }
            // SAFETY: 尚未回收，pid 仍屬於這個子行程；只送訊號。
            unsafe { libc::killpg(child.id() as libc::pid_t, libc::SIGKILL) };
            child.wait().unwrap();
            self.clean();
            if before == out.len() && before == 0 && commands.len() == 1 {
                return out; // 沙箱無法啟動
            }
            if out.len() < commands.len() {
                println!("逾時：{:?}", commands[out.len()]);
                out.push(false);
            }
        }
        out
    }

    fn clean(&self) {
        let work = self.dir.path().join("work");
        std::fs::remove_dir_all(&work).and_then(|()| std::fs::create_dir(&work)).unwrap();
    }
}

/// 系統有沒有這個 shell；沒有時印出原因。
pub(super) fn has(program: &str) -> bool {
    let found = Path::new(program).exists();
    if !found {
        println!("略過：沒有 {program}");
    }
    found
}
