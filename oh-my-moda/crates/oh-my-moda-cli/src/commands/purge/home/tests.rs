use super::*;

#[test]
fn only_an_absolute_home_is_accepted() {
    for value in [None, Some(""), Some("rel")] {
        assert!(purge_home(value.map(OsString::from)).is_err(), "{value:?}");
    }
    assert_eq!(purge_home(Some("/x".into())), Ok(PathBuf::from("/x")));
}
