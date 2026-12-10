**Task ID:** MAIN-CI-fail-c9555bf339c5-fix-platform-specific-daemonode
**From:** 協調器（手動）
**To:** triage（wD:pF8）
**Background:** PR #32 合入後移除了守護進程代碼的條件編譯，導致在非Unix平台（如Windows）上構建失敗，因為守護進程代碼依賴Unix特定API。
**Steps:**
1. 復原守護進程部分的條件編譯，使其僅在Unix平台上編譯。
2. 具體來說，將修改後的代碼恢復為：
   ```rust
   if args.background {
       // daemonize (fork/setsid) is unix-only; other platforms get a clear error
       // instead of a build failure.
       #[cfg(not(unix))]
       {
           eprintln!("Error: background sessions (--background) are currently supported only on Linux/macOS");
           std::process::exit(1);
       }
       #[cfg(unix)]
       {
           use std::io::Write as _;
           
           // Machine-readable stdout (subcommand path) keeps stdout clean; banner goes to stderr.
           if args.command.is_some() {
               eprintln!("Background mode started");
           } else {
               println!("Background mode started");
               let _ = std::io::stdout().flush();
           }
           
           use daemonize::{Daemonize, Stdio};
           use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
           let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
           // logs/ 與 ommd.log 以 0700/0600 建立（daemon 在 fork 前以呼叫者權限執行）
           let log_dir = cwd.join("logs");
           if let Err(e) = std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&log_dir) {
               eprintln!("Warning: cannot create {}: {}", log_dir.display(), e);
           }
           let daemon = match std::fs::OpenOptions::new()
               .create(true)
               .append(true)
               .mode(0o600)
               .open(log_dir.join("ommd.log"))
           {
               Ok(log_file) => Daemonize::new().stderr(Stdio::from(log_file)),
               Err(e) => {
                   eprintln!("Warning: cannot open {}: {} (daemon stderr will go to /dev/null)", log_dir.join("ommd.log").display(), e);
                   Daemonize::new()
               }
           }
           // Unique pid file per invocation: a shared fixed path makes concurrent
           // invocations fail the lock (ENOLCK), which silently killed the grandchild.
           // Note: file name uses the pre-fork pid; the file CONTENT is the grandchild pid.
           .pid_file(log_dir.join(format!("ommd-{}.pid", std::process::id())))
           .working_directory(&cwd)
           .umask(0o027)
           // stdout is inherited so the daemon's stdout matches non-background output (AC-036-01);
           // stdin goes to /dev/null (built-in) and stderr to logs/ommd.log.
           .stdout(Stdio::keep());
           
           match daemon.start() {
               // Parent process exits inside start(); the grandchild continues into async_main.
               Ok(_) => {}
               Err(e) => {
                   eprintln!("Failed to daemonize: {}", e);
                   std::process::exit(1);
               }
           }
       }
   }
   ```
3. 檢查構建以確保修復有效。
**裁決：** 派 swe 開新任務以修復此問題（因為這是一個代碼修復）。
**派出的單：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-c9555bf339c5-fix-platform-specific-daemonode-swe.md

## Reply
