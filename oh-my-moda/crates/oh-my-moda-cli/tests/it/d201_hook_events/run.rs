//! D-201 測試的 `ommd -p` 執行：有逾時，並保留結束碼。
use crate::harness::Env;
use std::fs::File;
use std::process::Stdio;
use std::time::{Duration, Instant};

const RUN_LIMIT: Duration = Duration::from_secs(60);

pub struct Out {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    /// 模型要求的 Bash 是否執行。
    pub ran: bool,
}

impl Out {
    /// stderr 中與 hook 事件、類型或外掛 hook 有關的警告行（已排序）。
    pub fn warnings(&self) -> Vec<&str> {
        let mut lines: Vec<&str> =
            self.stderr.lines().filter(|l| l.contains("will not run") || l.contains("not supported by ommd")).collect();
        lines.sort();
        lines
    }
}

/// `ommd -p go --permission-mode bypassPermissions <args>`；超過時限即終止並失敗。
pub fn print(env: &Env, vars: &[(&str, &str)], args: &[&str]) -> Out {
    let paths = (env.path("stdout"), env.path("stderr"));
    let mut child = env
        .command()
        .env("OMMD_TRUST_WORKSPACE", "1")
        .envs(vars.iter().copied())
        .args(["-p", "go", "--permission-mode", "bypassPermissions"])
        .args(args)
        .stdout(Stdio::from(File::create(&paths.0).unwrap()))
        .stderr(Stdio::from(File::create(&paths.1).unwrap()))
        .spawn()
        .unwrap();
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if start.elapsed() > RUN_LIMIT {
            let _ = child.kill();
            let _ = child.wait();
            panic!("ommd 逾時：{}", std::fs::read_to_string(&paths.1).unwrap_or_default());
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let read = |p| String::from_utf8_lossy(&std::fs::read(p).unwrap()).into_owned();
    Out { code: status.code(), stdout: read(&paths.0), stderr: read(&paths.1), ran: env.path("marker").exists() }
}
