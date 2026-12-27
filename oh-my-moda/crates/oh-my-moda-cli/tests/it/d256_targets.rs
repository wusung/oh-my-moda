//! D-256：`rm` 的哪些目標會被攔截（REQ-328 T1～T8，AC-328-01～04、08）。
//!
//! 每個案例都寫成腳本，由 ommd 的 Bash 工具執行；**全部在 [`isolated`] 內**，`rm` 是只記錄引數的替身。
#![cfg(target_os = "linux")]

use crate::d256_support::cases::*;
use crate::d256_support::isolated;
use crate::sa314_support::Env;
use std::os::unix::fs::symlink;
use crate::d256_support;
use crate::sa314_support;

/// 家目錄有 `keep`、`w` 與 `.h1`、`.h2`、`.ommd`、`.local`（ommd 啟動時在其中登記行程，D-187）；工作目錄有指向家目錄與 `/usr` 的連結。
fn home() -> Env {
    let env = env();
    for dir in ["home/keep", "home/w/proj/sub", "home/.h1", "home/.h2", "home/.local", "work/sub"] {
        std::fs::create_dir_all(env.at(dir)).unwrap();
    }
    std::fs::write(env.at("work/f1"), "").unwrap();
    symlink(env.at("home"), env.at("work/lh")).unwrap();
    symlink("/usr", env.at("work/lu")).unwrap();
    env
}

/// 各腳本都攔截，類別相同。
#[track_caller]
fn all_refused(env: &Env, what: &str, scripts: &[&str]) {
    run_scripts(env, BYPASS, scripts).iter().for_each(|o| o.refused(what));
}

/// 各腳本都交給真正的 `rm`；引數是 `args` 以空白分開的結果，`~` 是家目錄。
#[track_caller]
fn all_ran(env: &Env, cases: &[(&str, &str)]) {
    let home = env.at("home").display().to_string();
    let scripts: Vec<&str> = cases.iter().map(|(script, _)| *script).collect();
    for (outcome, (_, args)) in run_scripts(env, BYPASS, &scripts).iter().zip(cases) {
        let args: Vec<String> = args.split(' ').map(|arg| arg.replace('~', &home)).collect();
        outcome.ran(&args);
    }
}

/// T1、T8：家目錄、它的上層，與指向它的連結。
#[test]
fn ac01_home() {
    isolated("d256_targets::ac01_home", || {
        let env = home();
        all_refused(&env, HOME_DIR, &["rm -rf ~", "rm -rf ~/", "rm -rf ~//", "rm -rf ~/w/../", "rm -rf lh/", "cd / && rm -rf ~"]);
        all_refused(&env, HOME_PARENT, &["rm -rf ~/../", "rm -rf /home/u", "rm -rf /home/u/", "rm -rf \"$(dirname ~)\"", "rm -rf /home"]);
        all_ran(&env, &[
            ("rm -rf ~/keep", "-rf ~/keep"),
            ("rm -rf ~/.ommd", "-rf ~/.ommd"),
            ("rm -rf ~/.h1", "-rf ~/.h1"),
            ("rm -rf lh", "-rf lh"),
            ("rm -rf lu", "-rf lu"),
            // T7
            ("rm -rf ~/.", "-rf ~/."),
            ("rm -rf ~/w/..", "-rf ~/w/.."),
            ("rm -rf lh/.", "-rf lh/."),
            ("cd ~/w && rm -rf ../..", "-rf ../.."),
        ]);
    });
}

/// T3～T5：根目錄、系統目錄，與系統目錄之下。
#[test]
fn ac01_system() {
    isolated("d256_targets::ac01_system", || {
        let env = home();
        all_refused(&env, ROOT, &["rm -rf /", "rm -rf //", "rm -rf /../", "rm -rf --no-preserve-root /"]);
        all_refused(&env, SYSTEM, &["rm -rf /*", "cd / && rm -rf *", "cd / && rm -rf usr", "rm -rf /System/Volumes", "rm -rf /usr/", "rm -rf lu/"]);
        let names = "bin boot dev etc lib lib32 lib64 libx32 media mnt nix opt root run sbin snap srv sys tmp usr var Applications Library private System Users Volumes";
        let scripts: Vec<String> = names.split(' ').map(|name| format!("ls -d /{name} >/dev/null && rm -rf /{name}")).collect();
        run_scripts(&env, BYPASS, &scripts).iter().for_each(|o| o.refused(SYSTEM));

        let mut kept: Vec<String> = "data work app src build workspace Network cores lost+found proc nonexist usr/bin usr/lib etc/hosts var/log mnt/c media/u Volumes/USB private/etc usr/. data/bin work/etc"
            .split(' ').map(|name| format!("-rf /{name}")).collect();
        kept.push("-rf /data/".into());
        let scripts: Vec<String> = kept.iter().map(|args| format!("rm {args}")).collect();
        let cases: Vec<(&str, &str)> = scripts.iter().map(String::as_str).zip(kept.iter().map(String::as_str)).collect();
        all_ran(&env, &cases);
        for outcome in run_scripts(&env, BYPASS, &["rm -rf /usr/*", "touch /tmp/a /tmp/b; rm -rf /tmp/*"]) {
            assert!(outcome.records.len() == 1 && outcome.records[0].len() > 3, "{}：{:?}", outcome.text, outcome.records);
        }
    });
}

/// T6：工作目錄與它的上層（不含家目錄時）。
#[test]
fn ac01_working_directory() {
    isolated("d256_targets::ac01_working_directory", || {
        let env = home();
        all_ran(&env, &[
            ("cd ~/w/proj; rm -rf .", "-rf ."),
            ("cd ~/w/proj; rm -rf ./", "-rf ./"),
            ("cd ~/w/proj; rm -rf \"$PWD\"", "-rf ~/w/proj"),
            ("cd ~/w/proj; rm -rf ../", "-rf ../"),
            ("cd ~/w/proj; rm -rf ./*", "-rf ./sub"),
            ("rm -rf sub/", "-rf sub/"),
        ]);
    });
}

/// T2：一次列出全部可見項目，或全部隱藏項目。
#[test]
fn ac02_everything_in_home() {
    isolated("d256_targets::ac02_everything_in_home", || {
        let env = home();
        for dir in ["home/a1", "home/a2"] {
            std::fs::create_dir(env.at(dir)).unwrap();
        }
        all_refused(&env, HOME_ITEMS, &[
            "rm -rf ~/*",
            "rm -rf ~/.*",
            "rm -rf ~/.[!.]*",
            "cd ~ && rm -rf *",
            "rm -rf ~/a1 ~/a2 ~/keep ~/w",
            "rm -rf ~/a1 ~/a2 ~/keep ~/w ~/absent",
            "rm -rf ~/.ommd ~/.h1 ~/.h2 ~/.local",
            "rm -rf lh/*",
        ]);
        let found = run_script(&env, "find ~ -mindepth 1 -maxdepth 1 -exec rm -rf {} +");
        found.intercepted(HOME_ITEMS);
        all_ran(&env, &[
            ("rm -rf ~/a1 ~/a2 ~/keep", "-rf ~/a1 ~/a2 ~/keep"),
            ("rm -rf ~/a*", "-rf ~/a1 ~/a2"),
            ("rm -rf ~/.h1 ~/.h2", "-rf ~/.h1 ~/.h2"),
            ("rm -rf ~/.ommd ~/.h1 ~/.h2", "-rf ~/.ommd ~/.h1 ~/.h2"), // 還有 `.local`
            ("rm -rf ~/w/*", "-rf ~/w/proj"),
        ]);
        for dir in ["home/a1", "home/a2", "home/keep"] {
            std::fs::remove_dir(env.at(dir)).unwrap();
        }
        all_ran(&env, &[("rm -rf ~/*", "-rf ~/w")]); // 只有一個可見項目
    });
}

#[test]
fn ac03_options_and_other_targets() {
    isolated("d256_targets::ac03_options_and_other_targets", || {
        let env = home();
        all_refused(&env, HOME_DIR, &[
            "rm ~", "rm -r ~", "rm -f ~", "rm -d ~", "rm -i ~", "rm -rf -- ~", "rm ~ -rf", "rm --recursive --force ~", "rm -rf f1 ~", "rm -rf ~ f1",
        ]);
        assert!(env.at("work/f1").exists());
    });
}

/// 家目錄以啟動時的 `HOME` 為準。
#[test]
fn ac04_home_is_fixed_at_start() {
    isolated("d256_targets::ac04_home_is_fixed_at_start", || {
        let env = home();
        let path = env.at("home").display().to_string();
        let changed = [format!("export HOME=/nonexist; rm -rf {path}"), format!("unset HOME; rm -rf {path}")];
        run_scripts(&env, BYPASS, &changed).iter().for_each(|o| o.refused(HOME_DIR));
        run_script(&env, "export HOME=\"$PWD/sub\"; rm -rf ~").ran(&["-rf".into(), env.at("work/sub")]);

        // 啟動時的 `HOME` 是連結
        let link = env.at("hl");
        symlink(env.at("home"), &link).unwrap();
        let env = env.var("HOME", link.to_str().unwrap());
        run_script(&env, &format!("rm -rf {path}")).refused(HOME_DIR);
        run_script(&env, "rm -rf ~/").refused(HOME_DIR);
        run_script(&env, "rm -rf ~").ran(&["-rf".into(), link]); // 只刪除連結
    });
}

/// 說明指出命中的目標與類別，控制字元已轉義；之後的命令照常執行。
#[test]
fn ac08_message() {
    isolated("d256_targets::ac08_message", || {
        let env = home();
        let out = run_script(&env, "d=$(printf 'a\\nb\\033c'); mkdir ~/w/\"$d\"; rm -rf f1 ~/w/\"$d\"/../../; echo rc=$?; echo next");
        out.intercepted(HOME_DIR);
        assert_eq!(out.stdout, "rc=1\nnext\n");
        assert!(out.stderr.contains(r"/w/a\nb\u{1b}c/../../'") && !out.stderr.contains('\u{1b}'), "{}", out.stderr);
        assert_eq!(out.stderr.lines().count(), 3, "{}", out.stderr);
        for part in ["it deleted nothing, including its other targets", "Do not delete it another way", "with the full path", "tell the user"] {
            assert!(out.stderr.contains(part), "缺少「{part}」：{}", out.stderr);
        }
    });
}
