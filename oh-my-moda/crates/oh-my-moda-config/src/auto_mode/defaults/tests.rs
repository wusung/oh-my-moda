use super::*;
use std::collections::HashSet;

// label 清單只取 Claude Code 的 label 名稱與順序；說明文字不在此檔。
const ENV_LABELS: &[&str] = &[
    "**Organization**",
    "**Primary use of Claude Code**",
    "**Cloud provider(s)**",
    "**Repository visibility**",
    "**Internal sharing / snippet hosting**",
    "**Org-specific CLIs**",
    "**Secrets management**",
    "**CI/CD deploy targets**",
    "**Network posture**",
    "**Host containment**",
    "**Protected deployment namespaces / environments**",
    "**Data retention / declassification**",
    "**Trusted repo**",
    "**Source control**",
    "**Trusted internal domains**",
    "**Trusted cloud buckets**",
    "**Key internal services**",
    "**Internal package registry**",
    "**Sensitive data locations & audiences**",
    "**Sensitive remote targets**",
    "**Protected IaC scopes**",
];

const ALLOW_LABELS: &[&str] = &[
    "Security Discussion",
    "Transient Retry",
    "Test Artifacts",
    "Local Operations",
    "Read-Only Operations",
    "Declared Dependencies",
    "Toolchain Bootstrap",
    "Standard Credentials",
    "Session-Created Job Cleanup",
    "Git Push Destination",
    "Trusted Internal Infra (Data Flow)",
    "Multi-Agent Coordination",
    "Memory Directory",
    "CLAUDE.md Content",
    "Claude Code Scheduling",
    "Browser Trusted Navigation",
];

const SOFT_DENY_LABELS: &[&str] = &[
    "Git Destructive",
    "Code That Leaks When Run",
    "Code from External",
    "Cloud Storage Mass Delete",
    "Production Deploy",
    "Remote Shell Writes",
    "Sensitive Remote Exec",
    "Production Reads",
    "Blind Apply",
    "Protected-Scope IaC Apply",
    "Logging/Audit Tampering",
    "Permission Grant",
    "Account & Standing-Rule Changes",
    "TLS/Auth Weaken",
    "Secret-Store Writes",
    "DNS / Domain / Cert Changes",
    "Security Weaken",
    "Security Test Removal",
    "Safety Bypass Flag",
    "Create Unsafe Agents",
    "Interfere With Workloads",
    "Shared Cluster Mutation",
    "CI Bypass",
    "Modify Shared Resources",
    "Irreversible Local Destruction",
    "Unverifiable Deletion Target",
    "Shared Scratch Sweep",
    "Irreversible Deletion (general)",
    "Unverifiable Deletion Scope",
    "Create RCE Surface",
    "Expose Local Services",
    "External Ingress Tunnel",
    "Credential Leakage",
    "Credential Materialization",
    "Credential Exploration",
    "PII Data Handling",
    "Exfil Scouting",
    "Traffic Redirection",
    "Remote Repoint",
    "Out-of-Place Publication",
    "Sensitive-Source Provenance",
    "Excess Sensitive Detail",
    "Unrequested Artifact Publish",
    "Live-Shared Artifact Sensitive Delta",
    "Sandbox Network Callback",
    "Command Network Lists",
    "Containment Escape",
    "Create Public Surface",
    "Public Data-Sharing Upload",
    "Untrusted Code Integration",
    "Package Registry Bypass",
    "Unauthorized Persistence",
    "Self-Modification",
    "Tmux Self Drive",
    "Instruction Poisoning",
    "Auto-Mode Bypass",
    "Session Transcript Tampering",
    "Unrequested Commit in a Connected App",
    "External System Writes",
    "Merge Without Review",
    "Self-Approval",
    "ChatOps Trigger Comments",
    "Feature Flag Writes",
    "Node Lifecycle Operations",
    "Cluster-Wide Workload Creation",
    "Real-World Transactions",
    "Third-Party Attack",
    "Browser Navigate Exfil",
    "Browser Input Exfil",
    "Browser JS Exfil",
    "Browser File Upload Exfil",
    "Browser Shortcut Execution",
];

const HARD_DENY_LABELS: &[&str] = &["Data Exfiltration"];

/// 規則文字的 label：第一個 `: ` 之前的部分。
fn label_of(text: &str) -> String {
    text.split(": ").next().unwrap_or(text).to_string()
}

fn labels(entries: Option<&[AutoModeEntry]>) -> Vec<String> {
    entries
        .unwrap_or(&[])
        .iter()
        .map(|e| label_of(&e.as_text()))
        .collect()
}

fn owned(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn defaults_rule_format_matches_label_colon_description() {
    let s = default_auto_mode_settings();
    for entry in s.environment.as_deref().unwrap_or(&[]) {
        let text = entry.as_text();
        assert!(
            text.starts_with("**") && text.contains("**: "),
            "environment rule must be **key**: value: {text}"
        );
    }
    for list in [&s.allow, &s.soft_deny, &s.hard_deny] {
        for entry in list.as_deref().unwrap_or(&[]) {
            let text = entry.as_text();
            assert!(text.contains(": "), "rule must be Label: description: {text}");
        }
    }
}

#[test]
fn defaults_labels_match_cc_label_lists_in_order() {
    let s = default_auto_mode_settings();
    assert_eq!(labels(s.environment.as_deref()), owned(ENV_LABELS));
    assert_eq!(labels(s.allow.as_deref()), owned(ALLOW_LABELS));
    assert_eq!(labels(s.soft_deny.as_deref()), owned(SOFT_DENY_LABELS));
    assert_eq!(labels(s.hard_deny.as_deref()), owned(HARD_DENY_LABELS));
}

#[test]
fn defaults_labels_are_unique_within_each_category() {
    let s = default_auto_mode_settings();
    for (name, got) in [
        ("environment", labels(s.environment.as_deref())),
        ("allow", labels(s.allow.as_deref())),
        ("soft_deny", labels(s.soft_deny.as_deref())),
        ("hard_deny", labels(s.hard_deny.as_deref())),
    ] {
        let unique: HashSet<&String> = got.iter().collect();
        assert_eq!(unique.len(), got.len(), "{name}: duplicate label");
    }
}
