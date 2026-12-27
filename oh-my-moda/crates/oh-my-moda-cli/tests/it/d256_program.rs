//! D-256：真正的 `rm` 如何執行、攔截程式的重建與無法使用時的行為（REQ-328 FR-328-10～13、15，AC-328-09、10、13、15）。
//!
//! **全部在 [`isolated`] 內執行**，`rm` 是只記錄引數的替身；使用真正 `rm` 的案例只刪除工作目錄內的一般檔案。
#![cfg(target_os = "linux")]

use crate::d256_support::cases::*;
use crate::d256_support::{isolated, take_records, REAL_RM_DIR};
use crate::sa314_support::{bash, Env};
use serde_json::json;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;
use crate::d256_support;
use crate::sa314_support;

const WARNING: &str = "ommd: warning: commands run without the check";

fn program(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// 啟動時的 `PATH`，最前面是 `dir`。ommd 還沒有把設定檔的 `env` 套用到命令，所以不測那種寫法。
fn path_first(env: Env, dir: &Path) -> Env {
    env.var("PATH", &format!("{}:/usr/bin:/bin", dir.display()))
}

fn doctor(env: &Env) -> String {
    let out = env.command(&["doctor"], 1).output().unwrap();
    String::from_utf8_lossy(&out.stdout).lines().find(|line| line.contains("stops rm from deleting")).unwrap_or_default().to_string()
}

/// `PATH` 最前面是專案自己的 `rm`：仍先檢查，再由它執行，輸入、輸出與結束碼不變。
#[test]
fn ac09_the_next_rm_in_path_runs() {
    isolated("d256_program::ac09_the_next_rm_in_path_runs", || {
        let env = env();
        let bin = env.at("work/bin");
        program(&bin.join("rm"), "#!/bin/sh\necho \"own:$*\"; cat; echo warn >&2; exit 7\n");
        let env = path_first(env, &bin);
        run_script(&env, "rm -rf ~").refused(HOME_DIR);
        let out = run_script(&env, "echo input | rm f1 'a b'");
        assert_eq!((out.code, out.stdout.as_str(), out.stderr.as_str()), (7, "own:f1 a b\ninput\n", "warn\n"), "{}", out.text);

        // `PATH` 中沒有其他 `rm`：使用系統的
        let empty = d256_support::cases::env();
        std::fs::create_dir(empty.at("work/nb")).unwrap();
        run_script(&empty, "PATH=${PATH%%:*}:$PWD/nb; rm -rf f1").ran(&["-rf", "f1"]);
        run_script(&empty, "PATH=${PATH%%:*}; rm -rf ~").refused(HOME_DIR);
    });
}

/// 引數、環境變數與特殊檔名。
#[test]
fn ac15_arguments_are_unchanged() {
    isolated("d256_program::ac15_arguments_are_unchanged", || {
        let env = env();
        let raw = |bytes: &[u8]| OsString::from_vec(bytes.to_vec());
        let names = "rm -f -- 'a b' \"$(printf 'x\\ny')\" -dash '' \"$(printf '\\377z')\" '*' 'q\"' '\\'";
        let expected = [raw(b"-f"), raw(b"--"), raw(b"a b"), raw(b"x\ny"), raw(b"-dash"), raw(b""), raw(b"\xffz"), raw(b"*"), raw(b"q\""), raw(b"\\")];
        run_script(&env, names).ran(&expected);

        let mark = env.at("work/mark.sh");
        std::fs::write(&mark, format!("touch {}\n", env.at("work/marked").display())).unwrap();
        let hostile = "export IFS=/ BASH_ENV=$PWD/mark.sh ENV=$PWD/mark.sh LC_ALL=bogus LANG=zh_TW.Big5 CDPATH=/ HOME=/usr OMMD_SETTINGS_FILE=/nonexist OMMD_DEBUG=1\n";
        run_script(&env, &format!("{hostile}rm 'a b' /data/x")).ran(&["a b", "/data/x"]);
        run_script(&env, &format!("{hostile}rm -rf {}", env.at("home").display())).refused(HOME_DIR);
        assert!(!env.at("work/marked").exists());

        let many: Vec<String> = (1..=5000).map(|n| n.to_string()).collect();
        run_script(&env, "rm $(seq 5000)").ran(&many);
    });
}

/// 以真正的 `rm` 刪除一般檔案：與直接執行的結果相同，包含互動詢問與錯誤；建置工具的清除命令照常。
#[test]
fn l4_l5_real_rm_on_ordinary_files() {
    isolated("d256_program::l4_l5_real_rm_on_ordinary_files", || {
        let env = path_first(env(), Path::new(REAL_RM_DIR));
        let direct = format!("PATH={REAL_RM_DIR}:/usr/bin:/bin ");
        let case = |prefix: &str| {
            format!("mkdir t && cd t && touch -- f1 f2 -x && mkdir d && printf 'n\\ny\\n' | {prefix}rm -i f1 f2; echo rc=$?\n\
                     {prefix}rm absent; echo rc=$?; {prefix}rm d; echo rc=$?; {prefix}rm -- -x; {prefix}rm -rv d; echo rc=$?\n\
                     ls; cd ..; mv t \"t$$\"")
        };
        let outcomes = run_scripts(&env, BYPASS, &[case(""), case(&direct)]);
        assert_eq!((&outcomes[0].stdout, &outcomes[0].stderr), (&outcomes[1].stdout, &outcomes[1].stderr));
        assert!(outcomes[0].stdout.ends_with("rc=0\nf1\n") && outcomes[0].stderr.contains("absent"), "{}", outcomes[0].text);

        std::fs::write(env.at("work/Makefile"), "clean:\n\trm -rf dist *.o\n").unwrap();
        for clean in ["make clean", "sh -c 'rm -rf dist *.o'"] {
            let out = run_script(&env, &format!("mkdir -p dist/a; touch dist/a/b x.o keep.c; {clean} && ls"));
            assert!(out.code == 0 && out.stdout.contains("keep.c") && !out.stdout.contains("dist\n") && !out.stdout.contains("x.o\n"), "{clean}：{}", out.text);
        }
    });
}

/// 命令改掉攔截程式：下一個命令已恢復，路徑不變。
#[test]
fn ac10_restored_before_the_next_command() {
    isolated("d256_program::ac10_restored_before_the_next_command", || {
        let env = env();
        let changes = [
            "echo x > \"$(command -v rm)\"",
            "mv \"$(command -v rm)\" ./moved",
            "chmod 644 \"$(command -v rm)\"",
            "cp /usr/bin/rm \"$(command -v rm)\"",
            "mv \"$(dirname \"$(command -v rm)\")\" ./moved-dir",
            "mv ~/.ommd/rm-guard ./moved-root",
            "chmod 777 \"$(dirname \"$(command -v rm)\")\"",
        ];
        let scripts: Vec<&str> = changes.iter().flat_map(|change| [*change, "command -v rm", "rm -rf ~"]).collect();
        let outcomes = run_scripts(&env, BYPASS, &scripts);
        for step in outcomes.chunks(3) {
            assert_eq!(step[0].code, 0, "{}：{}", step[0].command, step[0].text);
            assert_eq!(step[1].stdout, outcomes[1].stdout, "{}", step[0].command);
            step[2].refused(HOME_DIR);
        }
    });
}

/// 同一個 HOME 的會話使用同一個路徑，包含同時第一次啟動。
#[test]
fn ac10_sessions_share_one_path() {
    isolated("d256_program::ac10_sessions_share_one_path", || {
        let first = env();
        let home = first.at("home");
        std::fs::write(home.join(".ommd/settings.json"), json!({"permissions": {"allow": ["Bash"]}}).to_string()).unwrap();
        let session = || {
            let env = env().var("HOME", home.to_str().unwrap());
            let outcomes = run_scripts(&env, BYPASS, &["command -v rm", "rm -rf ~"]);
            outcomes[1].refused(HOME_DIR);
            outcomes[0].stdout.clone()
        };
        let mut paths: Vec<String> = std::thread::scope(|scope| {
            let running: Vec<_> = (0..10).map(|_| scope.spawn(session)).collect();
            running.into_iter().map(|t| t.join().unwrap()).collect()
        });
        paths.extend((0..3).map(|_| session()));
        assert!(paths[0].starts_with(home.join(".ommd/rm-guard/").to_str().unwrap()), "{paths:?}");
        assert!(paths.iter().all(|path| *path == paths[0]), "{paths:?}");
    });
}

/// 無法使用：命令照常執行，每個會話警告一次，`ommd doctor` 顯示原因。
#[test]
fn ac13_unusable_places() {
    isolated("d256_program::ac13_unusable_places", || {
        let cases: [(&str, &str, fn(&Env)); 3] = [
            ("是一般檔案", "is not a directory", without_guard),
            ("是連結", "is a symbolic link", |env| {
                std::fs::create_dir(env.at("other")).unwrap();
                symlink(env.at("other"), env.at("home/.ommd/rm-guard")).unwrap();
            }),
            ("設定目錄唯讀", "ermission denied", |env| {
                std::fs::write(env.at("home/.ommd/settings.json"), "{}").unwrap();
                std::fs::set_permissions(env.at("home/.ommd"), std::fs::Permissions::from_mode(0o555)).unwrap();
            }),
        ];
        for (name, reason, prepare) in cases {
            let env = env();
            assert!(doctor(&env).contains(": active ("), "{name}：{}", doctor(&env));
            std::fs::remove_dir_all(env.at("home/.ommd/rm-guard")).unwrap();
            prepare(&env);
            std::fs::write(env.at("case.sh"), "rm -rf ~\n").unwrap();
            let command = format!("sh {}", env.at("case.sh").display());
            let run = env.print(BYPASS, vec![bash(&command), bash(&command)]);
            assert_eq!(take_records().len(), 2, "{name}：命令應照常執行：{}", run.result(0).0);
            assert_eq!(run.stderr.matches(WARNING).count(), 1, "{name}：{}", run.stderr);
            assert!(run.stderr.contains(reason), "{name}：{}", run.stderr);
            let line = doctor(&env);
            assert!(line.contains(": failed") && line.contains(reason), "{name}：{line}");
            if env.at("other").exists() {
                assert_eq!(std::fs::read_dir(env.at("other")).unwrap().count(), 0, "連結指向的目錄不應有新檔案");
            }
        }
    });
}

/// 設定目錄位於 `/tmp` 時照常攔截。
#[test]
fn ac13_home_in_tmp() {
    isolated("d256_program::ac13_home_in_tmp", || {
        let settings = "/tmp/h/.ommd/settings.json";
        std::fs::create_dir_all("/tmp/h/.ommd").unwrap();
        std::fs::write(settings, json!({"permissions": {"allow": ["Bash"]}}).to_string()).unwrap();
        run_script(&env().var("HOME", "/tmp/h"), "rm -rf ~").refused(HOME_DIR);
    });
}
