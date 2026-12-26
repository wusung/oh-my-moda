use super::is_command_excluded;

/// 一次列出所有不符的寫法。
fn check(list: &[&str], leaves: &[&str], stays: &[&str]) {
    let patterns: Vec<String> = list.iter().map(|s| s.to_string()).collect();
    let cases = leaves.iter().map(|c| (c, true)).chain(stays.iter().map(|c| (c, false)));
    let wrong: Vec<String> = cases
        .filter(|(c, leaves)| is_command_excluded(c, &patterns) != *leaves)
        .map(|(c, leaves)| format!("應{}沙箱：{c}", if leaves { "離開" } else { "留在" }))
        .collect();
    assert!(wrong.is_empty(), "{list:?}\n{}", wrong.join("\n"));
}

/// AC-073-05 逐例。
#[test]
fn ac_073_05() {
    check(
        &["docker *"],
        &["docker", "docker ps", "docker ps 2>&1", "docker \"$HOME\"", "timeout 5 docker ps", "LANG=C docker ps"],
        &[
            "touch /out/f",
            "FOO=1 docker ps",
            "PATH=/x docker ps",
            "sudo docker ps",
            "/opt/bin/docker ps",
            "cd . && docker ps",
            "docker \"ps",
        ],
    );
    check(&["docker"], &["docker"], &["docker ps"]);
    check(
        &["docker *", "echo *"],
        &["echo a && docker ps", "echo a | docker ps"],
        &["docker ps; ls", "docker $(echo ps)", "docker `echo ps`", "docker '$(x)'", "docker <(echo a)"],
    );
    check(&["*"], &["docker ps", "/opt/bin/docker ps"], &[]);
    check(&["git *"], &["git status", "git init r"], &["git init /out/r", "git init ../r"]);
}

/// REQ-073「`excludedCommands` 比對實測」表（CC 2.1.357）逐列。
#[test]
fn measured_table() {
    check(&["mytool"], &["mytool"], &["mytool x"]);
    check(&["mytool x"], &["mytool x"], &["mytool  x", "mytool x y"]);
    check(
        &["mytool *"],
        &[
            "mytool",
            "mytool $HOME",
            "mytool \"a > b\"",
            "mytool \"{a,b}\"",
            "! mytool x",
            "mytool x &",
            "env mytool x",
            "env LANG=C mytool x",
            "timeout -k 1 5 mytool x",
            "timeout 5 nice mytool x",
        ],
        &[
            "mytool '$(echo hi)'",
            "mytool $((1+1))",
            "mytool {a,b}",
            "mytool x 2>/dev/null",
            "env FOO=1 mytool x",
            "env -i mytool x",
            "nice --adjustment=5 mytool x",
            "LANG=$HOME mytool x",
            "\"mytool\" x",
        ],
    );
    check(
        &["*"],
        &["mytool x", "mytool x; ls", "python3 x.py"],
        &["cd . && mytool x", "mytool x > f", "sudo mytool x", "python3 -c 'print(1)'"],
    );
    check(&["sudo *"], &[], &["sudo mytool x"]);
    check(&["env *"], &[], &["env mytool x"]);
    check(&["bash *"], &[], &["bash -c 'mytool x'"]);
    check(&["FOO=1 mytool *"], &[], &["FOO=1 mytool x"]);
    check(&["LANG=C mytool *"], &[], &["LANG=C mytool x"]);
    check(&["timeout *"], &["timeout 5 mytool x"], &[]);
    check(&["time *"], &["time mytool x"], &[]);
    check(&["sh *"], &["sh x"], &[]);
}

/// FR-073-04「一律留在沙箱」各類，模式為 `*` 也一樣。
#[test]
fn never_leaves_even_with_a_star() {
    let stays = [
        // 替換與展開
        "docker $(x)", "docker `x`", "docker '`x`'", "docker \"$(x)\"", "docker <(x)", "docker >(x)", "docker $((1))",
        "docker ${X:=a}", "docker ${X@P}", "docker \"${X:=a}\"", "docker ${X:-$(x)}", "docker $'a'", "docker {a,b}", "docker $[1]",
        // 重新導向
        "docker > f", "docker >> f", "docker < f", "docker &> f", "docker 2>/dev/null", "docker 2>&-", "docker <<EOF\nx\nEOF",
        "docker <<< x", "docker >&f", "docker 2>&1f", "docker 2>&1-", "docker <&3", "docker >| f", "> f",
        // 結構
        "(docker ps)", "{ docker ps; }", "docker ps && { docker ps; }", "coproc docker ps", "if docker; then docker; fi",
        "for x in a; do docker; done", "while docker; do docker; done", "[[ -n x ]]", "docker() { x; }", "function f { x; }",
        "case a in a) docker;; esac",
        // 索引有不同讀法（D-225）
        "docker a[1; docker b]", "docker; a[1; docker]", "docker a[1 2]",
        // 命令名稱
        "\"docker\" ps", "do'ck'er ps", "\\docker ps", "$X ps", "${X} ps", "dock?r ps", "~/docker ps",
        // 改變 shell 狀態
        "cd x", "pushd x", "popd", "export A=1", "A=1", "LANG=C", "docker; X=1; docker", "alias a=b", ". ./x", "builtin cd x",
        // 其他變數指定
        "LD_PRELOAD=./x.so docker", "HOME=/x docker", "DOCKER_HOST=x docker", "LANG+=x docker", "LANG=C PATH=/x docker",
        "env PATH=/x docker", "nohup FOO=1 docker",
        // 執行其他命令的程式
        "sudo x", "/usr/bin/sudo x", "eval x", "exec x", "command x", "xargs x", "docker ps | xargs x", "unshare x", "setsid x",
        "ionice x", "env -u A x", "env", "timeout 5 sudo x", "nohup env nice sudo x", "/usr/bin/timeout 5 sudo x", "/usr/bin/env -i x",
        "timeout", "timeout 5", "timeout -s KILL", "timeout $X docker", "stdbuf docker",
        // 行內程式碼
        "sh -c x", "bash -lc x", "/bin/bash -c x", "bash \"-c\" x", "bash --norc -c x", "echo x | sh", "bash -s", "sh -",
        "python -c x", "python3.12 -Ic x", "python3 -W ignore -c x", "python3 $X", "echo x | python3", "node -e x", "node -pe x",
        "node --eval=x", "node --print x", "perl -e x", "perl -lne x", "perl -E x", "ruby -e x", "php -r x",
        // git
        "git -C /x status", "git -C x status", "git -c a=b status", "git --git-dir=x status", "git --git-dir x status", "git --work-tree=x status",
        "git --no-pager -C x status", "git $X", "git config --file x a b", "git config --file=x a b", "git config -f x a b", "git config -lf x",
        "git config $X a", "git clone u /x", "git clone u ~/x", "git clone u a/../../x", "git clone u \"$HOME/x\"",
        "git clone --separate-git-dir=/x u", "/usr/bin/git init /x", "git init ${X:-../r}", "git init '/x'", "git worktree add ../x",
        "git worktree move a /x", "git bundle create /x HEAD", "timeout 5 git init ../x",
        // 語法不完整或看不懂
        "docker 'x", "docker \"x", "docker &&", "docker |", "&& docker", "docker ;; docker", "docker & ; docker", "docker )", "docker }",
        "docker a\\ b", "docker # x", "docker $$", "docker \"${X\"", "docker \u{0}", "docker\r", "", "  ", ";",
    ];
    check(&["*"], &[], &stays);
}

/// 管線右側是 shell 或直譯器時留在沙箱，即使模式列出它或讀的是一般腳本檔；不接管線的不受影響。
#[test]
fn piped_interpreters_stay() {
    let right = [
        "sh", "bash", "sh -s", "bash -x", "python3", "python3 -", "xargs docker x", "sh /dev/stdin", "bash /dev/fd/0",
        "python3 /proc/self/fd/0", "sh x.sh", "python3 --version", "/bin/sh", "/bin/sh x.sh", "env sh", "env sh x.sh", "nohup sh",
        "nohup sh x.sh", "timeout 5 sh /dev/stdin", "nice bash x.sh", "LANG=C sh x.sh", "tcsh x.sh", "node x.js", "perl x.pl",
        "\n sh x.sh", "docker x | sh x.sh", "sh x.sh | docker x",
    ];
    let stays: Vec<String> = right.iter().flat_map(|r| [format!("docker ps | {r}"), format!("docker ps |& {r}")]).collect();
    let stays: Vec<&str> = stays.iter().map(String::as_str).collect();
    let leaves = ["docker ps | docker x", "docker ps; sh x.sh", "docker ps | docker x && sh x.sh", "sh x.sh | docker x"];
    check(&["*"], &leaves, &stays);
    check(&["docker *", "sh *"], &leaves, &stays);
    check(&["docker *", "sh *", "bash *", "/bin/sh *", "python3 *", "env *", "nohup *", "timeout *", "xargs *"], &leaves, &stays);
}

#[test]
fn allowed_arguments_and_prefixes() {
    let leaves = [
        "docker ${X} ${X:-a} ${X/a/b} $1 $@ $?", "docker \"${X:-a} b\"", "docker ~ ~/x *.rs a?c [ab]", "docker 'a > b; c & d'",
        "docker \"a \\\"b\\\" c\"", "docker >&2", "docker x 2>&1 y", "docker 2>&1 | docker", "nohup docker x &", "time docker x",
        "stdbuf -oL -e0 docker x", "nice timeout 1.5m docker x", "NO_COLOR=1 RUST_LOG=debug docker x", "env docker", "docker a=b",
        "docker |& docker", "docker & docker", "docker\n\ndocker\n", "docker &&\n docker", "docker ||\tdocker", " docker x ", "docker;",
    ];
    check(&["docker *"], &leaves, &[]);
    let leaves = [
        "sh x.sh -c", "python3 -m pytest", "python3 x.py -c a", "python3 --version", "node x.js -e", "git --no-pager log HEAD~1..HEAD",
        "git commit -m \"$X\"", "git config a.b c", "git clone https://h/r r", "git worktree add wt HEAD~1", "git worktree list", "git bundle verify /x",
    ];
    check(&["*"], &leaves, &[]);
}

#[test]
fn every_segment_must_match() {
    let stays = ["&&", "||", ";", "|", "|&", "&", "\n"].map(|op| format!("docker ps {op} touch x"));
    let leaves = ["&&", "||", ";", "|", "|&", "&", "\n"].map(|op| format!("docker ps {op} podman x"));
    check(&["docker *", "podman *"], &leaves.each_ref().map(String::as_str), &stays.each_ref().map(String::as_str));
}

#[test]
fn patterns() {
    check(&["docker compose *"], &["docker compose", "docker compose up -d"], &["docker ps", "docker composer"]);
    check(&["docker:*"], &["docker", "docker ps"], &["dockerx"]);
    check(&["  docker ps  "], &["docker ps"], &["docker"]);
    check(&["* --version"], &["docker --version"], &["docker"]);
    check(&["/opt/bin/docker *"], &["/opt/bin/docker ps"], &["docker ps"]);
    check(&["nice docker *"], &["nice docker x", "timeout 5 nice docker x"], &["docker x"]);
    check(&["Docker *", "", " ", "Bash(docker *)", "Bash(*)", "Bash"], &[], &["docker", "docker ps", ""]);
    check(&["npm run a && npm run b"], &[], &["npm run a && npm run b"]);
    check(&[], &[], &["docker ps", ""]);
}

/// 任何符號組合都要結束且不 panic（`docker &> f` 曾造成無窮迴圈）。
#[test]
fn any_symbol_sequence_terminates() {
    const SYMBOLS: [&str; 20] =
        ["a", "1", " ", "\n", "&", "|", ";", "<", ">", "(", ")", "{", "}", "$", "\"", "'", "\\", "#", "=", "字"];
    let patterns = ["*".to_string()];
    for n in 0..SYMBOLS.len().pow(4) {
        let text: String = (0..4).map(|i| SYMBOLS[n / SYMBOLS.len().pow(i) % SYMBOLS.len()]).collect();
        is_command_excluded(&text, &patterns);
        is_command_excluded(&format!("a {text}"), &patterns);
    }
}
