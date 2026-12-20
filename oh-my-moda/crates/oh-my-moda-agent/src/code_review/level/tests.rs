//! level → ReviewPlan 逐 level 斷言（lead 裁決 OQ-1；SA-294）。
use super::*;

#[test]
fn plan_low() {
    let p = plan(Level::Low);
    assert_eq!(p.reviewers, vec![Reviewer::Combined]);
    assert!(!p.verify);
    assert_eq!(p.max_findings, Some(5));
    assert!(!p.show_minor);
}

#[test]
fn plan_medium_is_default() {
    assert_eq!(DEFAULT_LEVEL, Level::Medium);
    let p = plan(Level::Medium);
    assert_eq!(p.reviewers, vec![Reviewer::Combined]);
    assert!(!p.verify);
    assert_eq!(p.max_findings, Some(10));
    assert!(!p.show_minor);
}

#[test]
fn plan_high() {
    let p = plan(Level::High);
    assert_eq!(p.reviewers, vec![Reviewer::Combined]);
    assert!(p.verify);
    assert_eq!(p.max_findings, Some(15));
    assert!(!p.show_minor);
}

#[test]
fn plan_xhigh() {
    let p = plan(Level::Xhigh);
    assert_eq!(p.reviewers, vec![Reviewer::Correctness, Reviewer::ClaudeMd, Reviewer::Security]);
    assert!(p.verify);
    assert_eq!(p.max_findings, Some(25));
    assert!(!p.show_minor);
}

#[test]
fn plan_max_shows_minor_and_unlimited() {
    let p = plan(Level::Max);
    assert_eq!(p.reviewers.len(), 3);
    assert!(p.verify);
    assert_eq!(p.max_findings, None);
    assert!(p.show_minor);
}

#[test]
fn level_parse_round_trip() {
    for l in Level::ALL {
        assert_eq!(Level::parse(l.as_str()), Some(l));
    }
    assert_eq!(Level::parse("ultra"), None);
    assert_eq!(Level::parse("HIGH"), None);
}

// REQ-060 OQ-3：ultra＝4 審查＋1 驗證、all、全顯示。
#[test]
fn plan_ultra_four_reviewers_one_verify() {
    let p = ultra_plan();
    assert_eq!(
        p.reviewers,
        vec![Reviewer::Correctness, Reviewer::Security, Reviewer::Conventions, Reviewer::Regression]
    );
    assert!(p.verify);
    assert_eq!(p.max_findings, None);
    assert!(p.show_minor);
}
