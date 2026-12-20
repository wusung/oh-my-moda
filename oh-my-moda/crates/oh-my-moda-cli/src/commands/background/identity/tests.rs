//! D-071: identity checks before signalling background session processes.
//! Tests only ever signal `sleep` processes they spawned themselves.

use super::*;
use crate::commands::background::store::BackgroundSessionRecord;

/// (e) comm containing spaces and `)` is skipped by splitting after the last `)`.
#[test]
fn parse_starttime_handles_comm_with_spaces_and_parens() {
    let fields: Vec<String> = (3..=22).map(|n| n.to_string()).collect();
    let stat = format!("1234 (we ird) name) S {} 23 24", fields[1..].join(" "));
    assert_eq!(parse_starttime(&stat), Some(22));
    assert_eq!(parse_starttime("1234 (x) S 1 2"), None);
    assert_eq!(parse_starttime("no parens"), None);
}

/// (f) records written before D-071 (no `pid_start`) still deserialize.
#[test]
fn old_record_without_pid_start_deserializes() {
    let raw = r#"{"id":"11111111-1111-4111-8111-111111111111","short_id":"11111111",
        "name":null,"status":"running","created_unix":1,"cwd":null,
        "agent_type":"default","pid":42,"pgid":42}"#;
    let rec: BackgroundSessionRecord = serde_json::from_str(raw).expect("old record");
    assert_eq!(rec.pid_start, None);
    assert_eq!(rec.pid, Some(42));
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use crate::commands::background::process::terminate;
    use std::process::{Child, Command};

    fn spawn_sleep() -> (Child, i32) {
        let child = Command::new("sleep").arg("30").spawn().expect("spawn sleep");
        let pid = child.id() as i32;
        (child, pid)
    }

    fn record(status: &str, pid: i32, pgid: Option<i32>, pid_start: Option<u64>) -> BackgroundSessionRecord {
        BackgroundSessionRecord {
            id: "11111111-1111-4111-8111-111111111111".to_string(),
            status: status.to_string(),
            pid: Some(pid),
            pgid,
            pid_start,
            ..Default::default()
        }
    }

    fn still_alive(pid: i32) -> bool {
        // SAFETY: signal 0 only checks existence of our own child.
        unsafe { libc::kill(pid, 0) == 0 }
    }

    fn cleanup(mut child: Child) {
        let _ = child.kill();
        let _ = child.wait();
    }

    /// (a) pid reused by an unrelated process: no signal, process survives;
    /// (d) live_status of that record is "exited".
    #[test]
    fn reused_pid_is_not_signalled_and_reports_exited() {
        let (child, pid) = spawn_sleep();
        let ticks = start_ticks(pid).expect("starttime");
        let rec = record("running", pid, Some(pid), Some(ticks + 1));
        assert!(!same_process(pid, rec.pid_start));
        assert!(!terminate(&rec));
        assert!(still_alive(pid), "unrelated process was signalled");
        assert_eq!(rec.live_status(), "exited");
        assert!(!rec.is_alive());
        cleanup(child);
    }

    /// (b) a stopped record is never signalled, even with a matching identity.
    #[test]
    fn stopped_record_is_not_signalled() {
        let (child, pid) = spawn_sleep();
        let rec = record("stopped", pid, None, start_ticks(pid));
        assert!(!terminate(&rec));
        assert!(still_alive(pid), "stopped record's pid was signalled");
        cleanup(child);
    }

    /// (c) matching identity: the process is terminated.
    #[test]
    fn matching_identity_is_terminated() {
        let (mut child, pid) = spawn_sleep();
        let rec = record("running", pid, None, start_ticks(pid));
        assert!(same_process(pid, rec.pid_start));
        assert!(terminate(&rec));
        let status = child.wait().expect("wait sleep");
        assert!(!status.success(), "sleep should have been killed: {status}");
    }

    /// Production layout: daemonize forks after setsid, so the supervisor
    /// (record pid) is a non-leader member of the recorded group. Stopping it
    /// must signal the whole group, taking the worker down too.
    #[test]
    fn non_leader_supervisor_stops_whole_group() {
        use std::os::unix::process::CommandExt;
        let mut worker = Command::new("sleep").arg("30").process_group(0).spawn().expect("leader");
        let group = worker.id() as i32;
        let mut sup = Command::new("sleep").arg("30").process_group(group).spawn().expect("member");
        let pid = sup.id() as i32;
        assert_ne!(pid, group);
        assert!(terminate(&record("running", pid, Some(group), start_ticks(pid))));
        assert!(!sup.wait().expect("wait member").success());
        assert!(!worker.wait().expect("wait leader").success(), "worker left orphaned");
    }

    /// A recorded pgid the verified pid no longer belongs to is not signalled.
    #[test]
    fn foreign_group_is_not_signalled() {
        use std::os::unix::process::CommandExt;
        let (mut target, pid) = spawn_sleep();
        let other = Command::new("sleep").arg("30").process_group(0).spawn().expect("other");
        let rec = record("running", pid, Some(other.id() as i32), start_ticks(pid));
        assert!(terminate(&rec));
        assert!(!target.wait().expect("wait target").success());
        assert!(still_alive(other.id() as i32), "foreign group was signalled");
        cleanup(other);
    }

    /// Records without `pid_start` fall back to the executable check: an
    /// unrelated `sleep` is not this test binary, so it is not ours.
    #[test]
    fn legacy_record_falls_back_to_executable_check() {
        let (child, pid) = spawn_sleep();
        assert!(!same_process(pid, None));
        assert!(!terminate(&record("running", pid, Some(pid), None)));
        assert!(still_alive(pid));
        assert!(same_process(std::process::id() as i32, None));
        cleanup(child);
    }
}
