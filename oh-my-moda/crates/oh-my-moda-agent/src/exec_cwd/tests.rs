use super::*;

#[tokio::test]
async fn unit_changes_do_not_reach_the_process_or_the_outer_caller() {
    let process = std::env::current_dir().unwrap();
    let outer = current().unwrap();
    assert_eq!(outer, process);
    let inner_target = process.join("unit-target");
    scope(async {
        assert_eq!(current().unwrap(), process, "a new unit starts in the caller's directory");
        set(&inner_target);
        assert_eq!(current().unwrap(), inner_target, "the unit sees its own directory");
    })
    .await;
    assert_eq!(std::env::current_dir().unwrap(), process, "the process directory is unchanged");
    assert_eq!(current().unwrap(), outer, "the caller keeps its directory after the unit ends");
}

#[tokio::test]
async fn sibling_units_are_isolated() {
    let base = std::env::current_dir().unwrap();
    let a = base.join("unit-a");
    let b = base.join("unit-b");
    let (seen_a, seen_b) = tokio::join!(
        scope(async {
            set(&a);
            tokio::task::yield_now().await;
            current().unwrap()
        }),
        scope(async {
            set(&b);
            tokio::task::yield_now().await;
            current().unwrap()
        }),
    );
    assert_eq!(seen_a, a);
    assert_eq!(seen_b, b);
}
