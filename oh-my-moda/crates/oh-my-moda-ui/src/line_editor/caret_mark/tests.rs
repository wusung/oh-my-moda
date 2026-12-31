use super::*;

#[test]
fn round_trips_and_saturates() {
    assert_eq!(parse(&encode(3, 0)), Some((3, 0)));
    assert_eq!(parse(b"\x1b[?99999999999999999999;0D"), Some((usize::MAX, 0)));
    for other in [&b"\x1b[D"[..], b"\x1b[?1D", b"\x1b[?;D", b"\x1b[?1;2;3D", b"\x1b[?-1;0D", b"\x1b[?1;0C"] {
        assert_eq!(parse(other), None, "{other:?}");
    }
}
