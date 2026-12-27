//! AC-292-10、11：各個入口都經同一個檢查；不需要模型的命令照常。

use crate::support::{model_json, Sandbox, ENDPOINT, KEY};

fn untrusted() -> Sandbox {
    let sb = Sandbox::new();
    sb.store_key();
    sb.write("proj/ommd.json", &model_json(ENDPOINT, ""));
    sb
}

#[test]
fn ac10_every_model_entry_point_is_blocked() {
    let cases: [&[&str]; 7] = [
        &["--list-models"],
        &["--model", "x", "-p", "hi"],
        &["--file", "file_abc:out.txt", "-p", "hi"],
        &["-p", "hi", "--output-format", "stream-json"],
        &["-p", "--replay-user-messages", "hi"],
        &["forward-subagent", "--subagent-type", "general-purpose", "--prompt", "hi"],
        &["agent-prompt", "general-purpose", "hi"],
    ];
    for args in cases {
        let sb = untrusted();
        let o = sb.run_with_stdin(args, "hi\n");
        eprintln!("case {args:?}");
        sb.assert_blocked(&o, "proj/ommd.json");
        assert!(!sb.path("proj/out.txt").exists());
    }
}

/// 互動入口先判定資料夾信任（D-114）：沒有終端機時直接報錯，一樣不送請求。
#[test]
fn interactive_entry_points_stop_at_folder_trust() {
    for args in [&["--interactive"][..], &["--interactive", "hi"], &["--remote-control"]] {
        let mut sb = untrusted();
        sb.env("OMMD_REMOTE_KEYS", "remote-fake");
        sb.env("OMMD_REMOTE_BIND", "127.0.0.1:0");
        let o = sb.run_with_stdin(args, "hi\n");
        assert_eq!((o.code, sb.hits()), (Some(1), 0), "{args:?} stderr: {}", o.stderr);
        assert!(o.stderr.contains("Error: this folder is not trusted: "), "{args:?} stderr: {}", o.stderr);
        assert_eq!(o.stdout, "", "{args:?}");
    }
}

/// 對照組：同樣的入口在受信任時真的會送出請求。
#[test]
fn trusted_entry_points_do_send() {
    let cases: [&[&str]; 4] = [
        &["--list-models"],
        &["--model", "x", "-p", "hi"],
        &["--file", "file_abc:out.txt", "-p", "hi"],
        &["--interactive"],
    ];
    for args in cases {
        let sb = untrusted();
        sb.trust(&[&sb.path("proj")]);
        let o = sb.run_with_stdin(args, "hi\n");
        eprintln!("case {args:?}");
        sb.assert_sent(&o, KEY);
    }
}

#[test]
fn auto_mode_critique_is_blocked() {
    let sb = untrusted();
    sb.write("home/.ommd/settings.json", r#"{"autoMode":{"allow":["run tests"]}}"#);
    sb.assert_blocked(&sb.run(&["auto-mode", "critique"]), "proj/ommd.json");
}

/// `ultrareview` 的資料夾確認與 endpoint 檢查共用同一份信任判定。
#[test]
fn ultrareview_untrusted_sends_nothing() {
    let sb = untrusted();
    let o = sb.run(&["ultrareview"]);
    assert_eq!((o.code, sb.hits()), (Some(1), 0), "stderr: {}", o.stderr);
    assert!(o.stderr.contains("--trust-workspace"), "stderr: {}", o.stderr);
}

#[test]
fn ac10_commands_without_model_requests_still_work() {
    for args in [&["auth", "status"][..], &["plugin", "list"], &["mcp", "list"]] {
        let sb = untrusted();
        let o = sb.run(args);
        assert_eq!((o.code, sb.hits()), (Some(0), 0), "{args:?} stderr: {}", o.stderr);
        assert!(!o.stderr.contains("not sending your API key"), "{args:?} stderr: {}", o.stderr);
        assert!(!o.stdout.contains(KEY), "{args:?}");
    }
}

#[test]
fn doctor_marks_untrusted_endpoint() {
    let sb = untrusted();
    let o = sb.run(&["doctor"]);
    assert_eq!(sb.hits(), 0);
    let line = o.stdout.lines().find(|l| l.contains("endpoint.test")).unwrap_or_default();
    assert!(line.contains("not trusted"), "stdout: {}\nstderr: {}", o.stdout, o.stderr);
    sb.trust(&[&sb.path("proj")]);
    let o = sb.run(&["doctor"]);
    assert!(!o.stdout.contains("not trusted"), "stdout: {}", o.stdout);
}
