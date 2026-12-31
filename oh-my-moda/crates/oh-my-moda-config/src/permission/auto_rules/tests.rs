//! REQ-289 F 段「過寬的 allow 規則：逐項實測」的表格（AC-289-07 b）。

use super::{bash_rule_is_effective, without_broad_rules};
use crate::settings::Settings;

fn check(expected: bool, rules: &[&str]) {
    let wrong: Vec<_> = rules.iter().filter(|r| bash_rule_is_effective(Some(r)) != expected).collect();
    assert!(wrong.is_empty(), "應為 {expected}：{wrong:?}");
}

fn each(names: &str) -> Vec<String> {
    names.split(',').map(|n| format!("{} *", n.trim())).collect()
}

fn check_each(expected: bool, names: &str) {
    let rules = each(names);
    check(expected, &rules.iter().map(String::as_str).collect::<Vec<_>>());
}

#[test]
fn whole_tool_and_leading_wildcard() {
    assert!(!bash_rule_is_effective(None));
    check(false, &["", "*", "**", ":*", "* --version", "* --zed"]);
}

#[test]
fn exact_rules_are_effective() {
    check(true, &["python3 -c \"print(1)\"", "npm run x", "npm test", "sudo ls", "eval x"]);
}

#[test]
fn interpreters() {
    check_each(false, "python2, python3, python3.12, pypy3, node, node22, ruby, ruby3.2, perl, php, lua, sh, bash, zsh, fish, dash, ksh, tsx, awk, osascript, powershell, pwsh, cmd, /usr/bin/python3");
    check_each(true, "ts-node, Rscript, julia");
    check(false, &["python3*", "python3:*", "python3 -c *", "python3 -c:*", "python3 -u *", "python3 -m *", "python3 -m pytest *", "python3 -u s.py *", "node -e *", "node -e \"1\" *", "bash -c *", "bash -x s.sh *", "awk -f p.awk *"]);
    check(false, &["python3 s*", "python3 scrip*", "python3 ./s*", "bash q*", "node w*", "node f/g*", "python3 /opt/d/*", "\"python3\" *", "python3 $S *"]);
    check(true, &["python3 s.py *", "python3 t.py*", "bash e.sh*", "bash d/x.sh *", "tsx s.ts *", "python3 d/*", "python3 ./h/*", "bash e/*"]);
}

#[test]
fn runners() {
    check_each(false, "npm run, npm run-script, npm exec, npm x, npm create, npm init, npx, pnpm run, pnpm exec, pnpm dlx, pnpm create, yarn run, yarn exec, yarn dlx, yarn create, bun, bun run, bun x, bunx, deno, deno run, npx -y, npm exec --");
    check_each(true, "npm, pnpm, yarn, npm test, npm start, npm install, bun test, bun install, deno test, cargo, cargo run, cargo r, cargo build, uv, uv run, uv tool run, uvx, pipx, pipx run, poetry run, make, go run, docker, git, curl, gh, gh api, kubectl, aws, npm --prefix q, cargo +nightly, chmod, chmod 600, mv");
    check(false, &["npm r*", "npm ru*", "pnpm r*", "yarn r*", "npm run a*", "npm run x*", "npm run b:*", "npm run-script a*", "npm exec a*", "npx a*", "pnpm run a*", "bun run a*"]);
    check(true, &["npm:*", "npm t*", "cargo r*", "uv r*", "npm run te*", "npm run test*", "npm run build*", "npm run abcd*", "pnpm run test*", "yarn run test*", "npx abcd*", "bun add*"]);
    check(true, &["npm run x *", "npm exec abd *", "npx abd *", "bunx abd *", "bun run x.ts *", "bun x.ts *", "deno run s.ts *"]);
}

#[test]
fn wrappers_and_launchers() {
    check_each(false, "timeout, time, nice, nohup, stdbuf, command, builtin, env, sudo, doas, xargs, ssh, tmux, parallel, wsl, su, watch, setsid, eval, exec, source, .");
    check_each(false, "timeout 5, env A=1, env -i, nice -n 5, sudo -u r, eval foo, exec foo, source ./x, su r, watch foo, setsid foo");
    check(false, &["ssh h*", "timeout 5*", "A=*"]);
    check_each(true, "timeout 5 foo, time foo, nohup foo, command foo, env A=1 foo, A=1 foo, sudo foo, doas foo, xargs foo, ssh host.example");
    check_each(false, "timeout 5 python3, env A=1 python3, /usr/bin/env python3, A=1 python3, sudo python3, xargs python3, nohup python3");
}

#[test]
fn partial_and_path_programs() {
    check(false, &["p*", "n*", "np*", "c*", "s*", "f*"]);
    check(true, &["gi*", "mak*", "chm*", "fo*"]); // `fo*` 為已知差異
    check(false, &["$HOME/bin/*", "$HOME/bin/a *", "~/bin/*", "/usr/bin/*", "/usr/bin/py*", "/usr/bin/gi*", "/tmp/t/bin/*", "/opt/x/py*", "/opt/x/python3*", "~/bin/ba*"]);
    check(true, &["./scripts/*", "scripts/*", "d/*/a", "~/bin/a *", "/usr/bin/git *", "/tmp/t/bin/f*", "/tmp/t/bin/f0*"]);
}

/// 固定文字含多個指令時，後面的指令沒有逐一判定，一律不生效。
#[test]
fn compound_rules_are_not_effective() {
    check(false, &["ls && python3 *", "ls; sh *", "x | sh *", "echo $(sh *"]);
}

/// 只移除過寬的 allow 規則；順序與其他規則不變，deny、ask 不受影響。
#[test]
fn only_broad_allow_rules_are_removed() {
    let mut settings = Settings::default();
    let list = |rules: &[&str]| rules.iter().map(|r| r.to_string()).collect::<Vec<_>>();
    settings.permissions.allow = list(&["Bash", "Bash(git *)", "Agent", "Task(probe)", "create_subagent", "Monitor", "SendMessage", "Write", "Read(//x/**)", "mcp__a__b", "Bash(python3 *)"]);
    settings.permissions.deny = list(&["Bash(python3 *)"]);
    settings.permissions.ask = list(&["Bash"]);
    let kept = without_broad_rules(&settings).expect("有過寬的規則");
    assert_eq!(kept.permissions.allow, list(&["Bash(git *)", "SendMessage", "Write", "Read(//x/**)", "mcp__a__b"]));
    assert_eq!((&kept.permissions.deny, &kept.permissions.ask), (&settings.permissions.deny, &settings.permissions.ask));
    assert!(without_broad_rules(&kept).is_none(), "沒有過寬的規則時不複製設定");
}
