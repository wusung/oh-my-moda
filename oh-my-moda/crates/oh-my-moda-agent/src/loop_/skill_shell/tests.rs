use super::*;

fn result(stdout: &str, stderr: &str, status: Value) -> Value {
    json!({ "stdout": stdout, "stderr": stderr, "status": status })
}

/// S4、S5、S9、S10：stderr 併入；沒有輸出時有固定文字；搜尋命令沒有結果不算失敗。
#[test]
fn outputs_and_failures() {
    let ok = |command: &str, value: Value| output_of(command, &value).unwrap();
    assert_eq!(ok("x", result("a\n", "", json!(0))), "a");
    assert_eq!(ok("x", result("  a\n", "b\n", json!(0))), "  a\nb");
    assert_eq!(ok("x", result("\n", "", json!(0))), NO_OUTPUT);
    assert_eq!(ok("grep a b", result("", "", json!(1))), NO_OUTPUT);
    let err = |command: &str, value: Value| output_of(command, &value).unwrap_err();
    assert_eq!(err("echo bad; exit 3", result("bad\n", "", json!(3))), "[stderr]\nbad");
    assert_eq!(err("grep a b", result("", "no file\n", json!(2))), "[stderr]\nno file");
    assert_eq!(err("false", result("", "", json!(1))), "exit code 1");
    assert_eq!(err("x", result("", "", Value::Null)), "terminated by a signal");
}
