use super::*;
use crate::env::SENSITIVE_ENV_VARS;

fn args(cmd: &Command) -> Vec<&str> {
    cmd.get_args().map(|a| a.to_str().unwrap()).collect()
}

fn assert_no_credentials(cmd: &Command) {
    for name in SENSITIVE_ENV_VARS {
        assert!(cmd.get_envs().any(|(k, v)| k == *name && v.is_none()), "{name}");
    }
}

#[test]
fn every_form_uses_sh_and_drops_credentials() {
    let shell = current();
    assert_eq!(shell, &Shell::sh());
    assert_eq!(shell.path(), Path::new("sh"));

    let cmd = shell.command("echo a b");
    assert_eq!((cmd.get_program().to_str(), args(&cmd)), (Some("sh"), vec!["-c", "echo a b"]));
    assert_no_credentials(&cmd);

    let mut wrapper = Command::new("wrapper");
    wrapper.arg("--");
    shell.append_to(&mut wrapper, Path::new("/bin/sh"), "echo a b");
    assert_eq!((wrapper.get_program().to_str(), args(&wrapper)), (Some("wrapper"), vec!["--", "/bin/sh", "-c", "echo a b"]));
    assert_no_credentials(&wrapper);

    let cmd = shell.script(Path::new("dir/run.sh"));
    assert_eq!((cmd.get_program().to_str(), args(&cmd)), (Some("sh"), vec!["dir/run.sh"]));
    assert_no_credentials(&cmd);
}
