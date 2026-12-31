use std::path::Path;

use super::*;

#[test]
fn cwd_task() {
    assert_eq!(
        task_from_cwd(Path::new("/x/SA-204-swe-ommd/oh-my-moda")),
        Some("SA-204-swe-ommd".into())
    );
    assert_eq!(task_from_cwd(Path::new("/x/oh-my-moda")), None);
}

#[test]
fn compatible() {
    assert!(task_compatible(&Some("SA-204".into()), &Some("SA-204".into())));
    assert!(task_compatible(&None, &None));
    assert!(task_compatible(&None, &Some("SA-204".into())));
    assert!(!task_compatible(&Some("SA-204".into()), &Some("SA-205".into())));
    assert!(!task_compatible(&Some("SA-204".into()), &None));
}

#[test]
fn validate() {
    assert!(validate_task_correspondence(&Some("SA-204".into()), &Some("SA-205".into())).is_err());
    assert!(validate_task_correspondence(&Some("SA-204".into()), &Some("SA-204".into())).is_ok());
}
