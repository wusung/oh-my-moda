use super::*;
use std::ffi::OsString;

#[test]
fn only_an_absolute_home_is_accepted() {
    for value in [None, Some(""), Some("rel")] {
        assert!(absolute(value.map(OsString::from)).is_err(), "{value:?}");
    }
    assert_eq!(absolute(Some("/x".into())), Ok(PathBuf::from("/x")));
}
