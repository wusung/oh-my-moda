use super::*;

fn drawn_text(rows: &[&str], drawn: &mut usize) -> String {
    let rows: Vec<String> = rows.iter().map(|r| r.to_string()).collect();
    let mut out = Vec::new();
    draw(&mut out, &rows, drawn).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn redraw_moves_back_over_the_previous_rows() {
    let mut drawn = 0;
    assert_eq!(drawn_text(&["a", "b"], &mut drawn), "\r\x1b[2Ka\r\n\r\x1b[2Kb\r\n");
    assert_eq!(drawn_text(&["c", "d"], &mut drawn), "\x1b[2A\r\x1b[2Kc\r\n\r\x1b[2Kd\r\n");
}

#[test]
fn fewer_rows_blank_out_the_rest() {
    let mut drawn = 0;
    drawn_text(&["a", "b", "c"], &mut drawn);
    assert_eq!(drawn_text(&["x"], &mut drawn), "\x1b[3A\r\x1b[2Kx\r\n\r\x1b[2K\r\n\r\x1b[2K\r\n");
    // 游標仍在三列之後，下次要從同一處蓋掉。
    assert_eq!(drawn, 3);
}

#[test]
fn more_rows_extend_the_drawn_area() {
    let mut drawn = 0;
    drawn_text(&["a"], &mut drawn);
    assert_eq!(drawn_text(&["x", "y"], &mut drawn), "\x1b[1A\r\x1b[2Kx\r\n\r\x1b[2Ky\r\n");
    assert_eq!(drawn, 2);
}
