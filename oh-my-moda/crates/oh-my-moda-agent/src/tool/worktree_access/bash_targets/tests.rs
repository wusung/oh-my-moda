use super::*;

fn p(s: &str) -> Target {
    Target::Path { path: s.to_string(), git: false }
}

fn pg(s: &str) -> Target {
    Target::Path { path: s.to_string(), git: true }
}

fn d(s: &str) -> Target {
    Target::Dynamic(s.to_string())
}

#[test]
fn redirections_are_targets() {
    assert_eq!(write_targets("echo x > a"), vec![p("a")]);
    assert_eq!(write_targets("echo x >a"), vec![p("a")]);
    assert_eq!(write_targets("echo x >> a"), vec![p("a")]);
    assert_eq!(write_targets("echo x >| a"), vec![p("a")]);
    assert_eq!(write_targets("echo x 2>a"), vec![p("a")]);
    assert_eq!(write_targets("echo x &>a"), vec![p("a")]);
    assert_eq!(write_targets("echo x <> a"), vec![p("a")]);
    assert_eq!(write_targets("echo x > a; echo RC=$?"), vec![p("a")]);
}

#[test]
fn fd_duplication_and_input_are_not_targets() {
    assert_eq!(write_targets("cargo test 2>&1 | tail -5"), Vec::<Target>::new());
    assert_eq!(write_targets("echo x 2>&-"), Vec::<Target>::new());
    assert_eq!(write_targets("cat < in.txt"), Vec::<Target>::new());
    assert_eq!(write_targets("cat <<< text"), Vec::<Target>::new());
}

#[test]
fn quoting_escapes_and_comments() {
    assert_eq!(write_targets("echo '> a'"), Vec::<Target>::new());
    assert_eq!(write_targets("echo \"a > b\""), Vec::<Target>::new());
    assert_eq!(write_targets("echo x \\> a"), Vec::<Target>::new());
    assert_eq!(write_targets("echo x # > a"), Vec::<Target>::new());
    assert_eq!(write_targets("echo a#b > c"), vec![p("c")]);
    assert_eq!(write_targets("echo x > 'a b'"), vec![p("a b")]);
    assert_eq!(write_targets("echo x > \"a b\""), vec![p("a b")]);
}

#[test]
fn heredoc_body_is_not_parsed() {
    assert_eq!(write_targets("cat <<EOF > a\n> b\nEOF\necho x > c"), vec![p("a"), p("c")]);
    assert_eq!(write_targets("cat <<'EOF'\nrm x\nEOF"), Vec::<Target>::new());
}

#[test]
fn write_commands_targets() {
    assert_eq!(write_targets("echo x | tee a b"), vec![p("a"), p("b")]);
    assert_eq!(write_targets("echo x |tee a"), vec![p("a")]);
    assert_eq!(write_targets("cp x a"), vec![p("a")]);
    assert_eq!(write_targets("cp -r src dst/"), vec![p("dst/")]);
    assert_eq!(write_targets("cp -t d x y"), vec![p("d")]);
    assert_eq!(write_targets("cp -t d x y > z"), vec![p("z"), p("d")]);
    assert_eq!(write_targets("mv x a"), vec![p("x"), p("a")]);
    assert_eq!(write_targets("mv /w2/f mine"), vec![p("/w2/f"), p("mine")]);
    assert_eq!(write_targets("mv -t d /w2/f"), vec![p("/w2/f"), p("d")]);
    assert_eq!(write_targets("mv /w2 /tmp/x"), vec![p("/w2"), p("/tmp/x")]);
    assert_eq!(write_targets("ln -s /w2/x l"), vec![p("l")]);
    assert_eq!(write_targets("rm -rf a b"), vec![p("a"), p("b")]);
    assert_eq!(write_targets("rm -- -x"), vec![p("-x")]);
    assert_eq!(write_targets("touch a"), vec![p("a")]);
    assert_eq!(write_targets("mkdir -p a/b"), vec![p("a/b")]);
    assert_eq!(write_targets("dd if=x of=a"), vec![p("a")]);
    assert_eq!(write_targets("cp a /w2/b"), vec![p("/w2/b")]);
}

#[test]
fn vcs_and_build_path_options() {
    assert_eq!(write_targets("git -C /w2 status"), vec![pg("/w2")]);
    assert_eq!(write_targets("git --git-dir=/w2/.git log"), vec![pg("/w2/.git")]);
    assert_eq!(write_targets("cargo build --manifest-path /w2/Cargo.toml"), vec![p("/w2/Cargo.toml")]);
    assert_eq!(write_targets("git status"), Vec::<Target>::new());
    assert_eq!(write_targets("cargo build"), Vec::<Target>::new());
}

#[test]
fn find_write_options() {
    assert_eq!(write_targets("find /w2 -name x"), Vec::<Target>::new());
    assert_eq!(write_targets("find /w2 -delete"), vec![p("/w2")]);
    assert_eq!(write_targets("find . -fprint out.txt"), vec![p("."), p("out.txt")]);
    assert_eq!(write_targets("find . -exec rm {} \\;"), vec![p("."), d("{}")]);
    assert_eq!(
        write_targets("find /w2 -exec sh -c 'echo x > a' \\;"),
        vec![p("/w2"), p("a")]
    );
}

#[test]
fn wrappers_and_reserved_words_are_skipped() {
    assert_eq!(write_targets("if true; then echo x > a; fi"), vec![p("a")]);
    assert_eq!(write_targets("{ echo x > a; }"), vec![p("a")]);
    assert_eq!(write_targets("FOO=1 echo x > a"), vec![p("a")]);
    assert_eq!(write_targets("command rm a"), vec![p("a")]);
    assert_eq!(write_targets("nohup tee a"), vec![p("a")]);
}

#[test]
fn nested_shells_and_eval() {
    assert_eq!(write_targets("sh -c 'echo x > a'"), vec![p("a")]);
    assert_eq!(write_targets("bash -lc \"echo x > a\""), vec![p("a")]);
    assert_eq!(write_targets("bash -o pipefail -c 'rm a'"), vec![p("a")]);
    assert_eq!(write_targets("eval 'echo x > a'"), vec![p("a")]);
    assert_eq!(write_targets("sh -c \"echo x > \\$T\""), vec![d("$T")]);
    assert_eq!(write_targets("sh -c \"echo x > $T\""), vec![d("echo x > $T")]);
    assert_eq!(write_targets("sh script.sh"), Vec::<Target>::new());
}

#[test]
fn xargs_with_writers_is_dynamic() {
    assert_eq!(write_targets("ls | xargs rm"), vec![d("rm")]);
    assert_eq!(write_targets("ls | xargs grep x"), Vec::<Target>::new());
}

#[test]
fn expansions_are_dynamic() {
    assert_eq!(write_targets("echo x > $T"), vec![d("$T")]);
    assert_eq!(write_targets("T=a; echo x > $T"), vec![d("$T")]);
    assert_eq!(write_targets("echo x > \"$T\""), vec![d("$T")]);
    assert_eq!(write_targets("echo x > ${T}"), vec![d("${T}")]);
    assert_eq!(write_targets("echo x > $(echo a)"), vec![d("$(echo a)")]);
    assert_eq!(write_targets("echo x > `echo a`"), vec![d("`echo a`")]);
    assert_eq!(write_targets("echo x > a*"), vec![d("a*")]);
    assert_eq!(write_targets("echo x > '$T'"), vec![p("$T")]);
    assert_eq!(write_targets("$CMD x > a"), vec![p("a"), d("$CMD")]);
    assert_eq!(write_targets("echo x > ~other/n"), vec![d("~other/n")]);
    assert_eq!(write_targets("echo x > >(cat)"), vec![d("(process substitution)")]);
}

#[test]
fn home_expansion() {
    let home = env::var("HOME").unwrap_or_default();
    if home.is_empty() {
        return;
    }
    assert_eq!(write_targets("echo x > ~/n"), vec![p(&format!("{home}/n"))]);
}

#[test]
fn cd_to_absolute_dir_resolves_relative_targets() {
    assert_eq!(write_targets("cd /w2 && echo x > f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("cd /w2 && echo x > /w1/f"), vec![p("/w1/f")]);
    assert_eq!(write_targets("cd /w1 && git add src/a.rs"), vec![p("/w1/src/a.rs"), pg("/w1")]);
    assert_eq!(write_targets("cd /w1 && echo x > f"), vec![p("/w1/f")]);
    assert_eq!(write_targets("cd /w1 && mkdir docs"), vec![p("/w1/docs")]);
    assert_eq!(write_targets("cd /w1/ && rm f"), vec![p("/w1/f")]);
    assert_eq!(write_targets("cd /w1 && cd sub && rm f"), vec![p("/w1/sub/f")]);
    assert_eq!(write_targets("cd /w1 && cd ../w2 && rm f"), vec![d("f")]);
    assert_eq!(write_targets("cd /w1/../w2 && rm f"), vec![d("f")]);
    assert_eq!(write_targets("cd / && rm f"), vec![d("f")]);
    assert_eq!(write_targets("pushd sub; touch f"), vec![d("f")]);
    assert_eq!(write_targets("echo $(cd /w2; echo x > f)"), vec![p("/w2/f")]);
}

#[test]
fn read_only_commands_have_no_targets() {
    assert_eq!(write_targets("ls -la"), Vec::<Target>::new());
    assert_eq!(write_targets("cat /etc/passwd"), Vec::<Target>::new());
    assert_eq!(write_targets("[ -f x ] && echo ok"), Vec::<Target>::new());
    assert_eq!(write_targets("echo x > /dev/null"), vec![p("/dev/null")]);
}

#[test]
fn depth_limit_is_fail_closed() {
    assert_eq!(script("echo x > a", MAX_DEPTH + 1, Cwd::Original), vec![d("echo x > a")]);
}

#[test]
fn git_and_cargo_path_subcommands() {
    assert_eq!(write_targets("git worktree remove --force /w2"), vec![p("/w2")]);
    assert_eq!(write_targets("git rm /w2/f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("git mv a /w2/b"), vec![p("a"), p("/w2/b")]);
    assert_eq!(write_targets("git -C /w1 rm /w2/f"), vec![p("/w2/f"), pg("/w1")]);
    assert_eq!(write_targets("cargo new /w2/x"), vec![p("/w2/x")]);
    assert_eq!(write_targets("git status /w2"), Vec::<Target>::new());
    assert_eq!(write_targets("git worktree lock /w2"), Vec::<Target>::new());
    assert_eq!(write_targets("git worktree unlock \"$PWD\""), Vec::<Target>::new());
    assert_eq!(write_targets("git worktree $A /w2"), vec![d("$A"), p("/w2")]);
    assert_eq!(write_targets("git $SUB /w2/f"), vec![p("/w2/f")]);
}

#[test]
fn wrapper_option_values_are_skipped() {
    assert_eq!(write_targets("nice -n 5 rm /w2/f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("timeout 5 rm /w2/f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("timeout -s KILL 5 rm /w2/f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("nice --adjustment=5 rm a"), vec![p("a")]);
    assert_eq!(write_targets("sudo -u root tee a"), vec![p("a")]);
    assert_eq!(write_targets("nice rm a"), vec![p("a")]);
    assert_eq!(write_targets("setsid rm /w2/f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("ionice -c 3 rm /w2/f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("ionice -c3 rm /w2/f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("setsid -f nice -n 5 rm /w2/f"), vec![p("/w2/f")]);
}

#[test]
fn relative_cd_resolves_relative_targets_under_original_cwd() {
    assert_eq!(write_targets("cd oh-my-moda && cargo test"), vec![p("oh-my-moda")]);
    assert_eq!(write_targets("cd oh-my-moda && git commit -am x"), vec![pg("oh-my-moda")]);
    assert_eq!(write_targets("cd oh-my-moda && echo x > f"), vec![p("oh-my-moda/f")]);
    assert_eq!(write_targets("cd a; cd b; rm f"), vec![p("a/b/f")]);
    assert_eq!(write_targets("cd a; cd b; touch f"), vec![p("a/b/f")]);
    assert_eq!(write_targets("cd a; pushd b; touch f"), vec![d("f")]);
    assert_eq!(write_targets("cd sub && rm ../f"), vec![d("../f")]);
    assert_eq!(write_targets("cd ../x && echo x > f"), vec![d("f")]);
    assert_eq!(write_targets("cd sub && echo x > /w2/f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("env -C sub rm f"), vec![p("sub/f")]);
}

#[test]
fn wrapper_chdir_resolves_relative_targets() {
    assert_eq!(write_targets("env -C /w2 rm f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("sudo -D /w2 rm f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("env --chdir=/w2 rm f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("env -C/w2 rm f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("env -iC/w2 rm f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("env -C /w2 rm /w1/f"), vec![p("/w1/f")]);
    assert_eq!(write_targets("env -C /w2 rm f > g"), vec![p("g"), p("/w2/f")]);
    assert_eq!(write_targets("env -C /w2/.. rm f"), vec![d("f")]);
    assert_eq!(write_targets("env FOO=1 nice -n 5 rm /w2/f"), vec![p("/w2/f")]);
}

#[test]
fn copy_link_target_dir_forms() {
    assert_eq!(write_targets("cp -rt /w2/dir a b"), vec![p("/w2/dir")]);
    assert_eq!(write_targets("cp -t/w2/dir a"), vec![p("/w2/dir")]);
    assert_eq!(write_targets("ln -sft /w2 a"), vec![p("/w2")]);
    assert_eq!(write_targets("cp --target-dir=/w2 a"), vec![p("/w2")]);
    assert_eq!(write_targets("cp --target-dir /w2 a"), vec![p("/w2")]);
    assert_eq!(write_targets("cp -St /w2 a"), vec![p("a")]);
}

#[test]
fn cargo_fmt_and_rustfmt_path_operands() {
    assert_eq!(write_targets("cargo fmt -- /w2/src/lib.rs"), vec![p("/w2/src/lib.rs")]);
    assert_eq!(write_targets("cargo fmt --all"), Vec::<Target>::new());
    assert_eq!(write_targets("rustfmt /w2/src/lib.rs"), vec![p("/w2/src/lib.rs")]);
}

#[test]
fn cwd_switch_makes_pathless_write_subcommands_targets() {
    assert_eq!(write_targets("git reset --hard"), Vec::<Target>::new());
    assert_eq!(write_targets("cd /w2 && git reset --hard"), vec![pg("/w2")]);
    assert_eq!(write_targets("cd /w2 && git clean -fdx"), vec![pg("/w2")]);
    assert_eq!(write_targets("cd /w2 && git checkout -f"), vec![pg("/w2")]);
    assert_eq!(write_targets("cd /w2 && git commit -am x"), vec![pg("/w2")]);
    assert_eq!(write_targets("cd /w2 && git stash"), vec![pg("/w2")]);
    assert_eq!(write_targets("cd /w2 && cargo clean"), vec![p("/w2")]);
    assert_eq!(write_targets("cd /w1 && git commit -am x"), vec![pg("/w1")]);
    assert_eq!(write_targets("cd /w2 && git status"), vec![pg("/w2")]);
    assert_eq!(write_targets("cd /w2 && git -C /w1 reset --hard"), vec![pg("/w1")]);
    assert_eq!(write_targets("cd /w2; cd /w1; git reset --hard"), vec![pg("/w1")]);
    assert_eq!(write_targets("cd sub && git reset --hard"), vec![pg("sub")]);
    assert_eq!(write_targets("cd ../x && git reset --hard"), vec![pg("../x")]);
    assert_eq!(write_targets("cd sub && cd /w2 && git reset --hard"), vec![pg("/w2")]);
    assert_eq!(write_targets("cd; git reset --hard"), Vec::<Target>::new());
    assert_eq!(write_targets("env -C /w2 git clean -fdx"), vec![pg("/w2")]);
    assert_eq!(write_targets("sudo -D /w2 git reset --hard"), vec![pg("/w2")]);
    assert_eq!(write_targets("env -iC /w2 cargo clean"), vec![p("/w2")]);
    assert_eq!(write_targets("env -C /w2 cargo metadata"), Vec::<Target>::new());
}

#[test]
fn subshell_restores_cwd_after_close_paren() {
    assert_eq!(write_targets("(cd sub); echo x > l_rel"), vec![p("l_rel")]);
    assert_eq!(write_targets("(cd sub) && rm f"), vec![p("f")]);
    assert_eq!(write_targets("(cd sub; touch f); touch g"), vec![p("sub/f"), p("g")]);
    assert_eq!(write_targets("(cd /w2; git reset --hard); git status"), vec![pg("/w2")]);
    assert_eq!(write_targets("(cd sub; cd ../x); touch f"), vec![p("f")]);
    assert_eq!(write_targets("touch a) ; touch f"), vec![p("a"), d("f")]);
}

#[test]
fn git_archive_output_and_cargo_vendor_path() {
    assert_eq!(write_targets("git archive -o /w2/f HEAD"), vec![p("/w2/f")]);
    assert_eq!(write_targets("git archive --output=/w2/f HEAD"), vec![p("/w2/f")]);
    assert_eq!(write_targets("git archive --output /w2/f HEAD"), vec![p("/w2/f")]);
    assert_eq!(write_targets("git archive -o/w2/f HEAD"), vec![p("/w2/f")]);
    assert_eq!(write_targets("git archive HEAD /w2/f"), Vec::<Target>::new());
    assert_eq!(write_targets("git format-patch -o /w2/d HEAD~1"), vec![p("/w2/d")]);
    assert_eq!(write_targets("git -C /w2 archive -o f HEAD"), vec![p("f"), pg("/w2")]);
    assert_eq!(write_targets("cd /w2 && git archive HEAD"), vec![pg("/w2")]);
    assert_eq!(write_targets("cargo vendor /w2/vendor"), vec![p("/w2/vendor")]);
}

#[test]
fn wrapper_directory_applies_only_to_wrapped_command() {
    assert_eq!(write_targets("env -C sub true; echo x > l_rel"), vec![p("l_rel")]);
    assert_eq!(write_targets("sudo -D sub true; echo x > l_rel"), vec![p("l_rel")]);
    assert_eq!(write_targets("env -C /w2 ls; echo x > f"), vec![p("f")]);
    assert_eq!(write_targets("env -C sub true && rm f"), vec![p("f")]);
    assert_eq!(write_targets("env -C sub rm f; rm g"), vec![p("sub/f"), p("g")]);
}

#[test]
fn cargo_install_root_and_path_are_targets() {
    assert_eq!(write_targets("cargo install --root /w2 foo"), vec![p("/w2")]);
    assert_eq!(write_targets("cargo install --root=/w2 foo"), vec![p("/w2")]);
    assert_eq!(write_targets("cargo install --path /w2/x"), vec![p("/w2/x")]);
    assert_eq!(write_targets("cargo install --path=sub"), vec![p("sub")]);
    assert_eq!(write_targets("cargo install --root /w2 --path sub"), vec![p("/w2"), p("sub")]);
    assert_eq!(write_targets("cargo install foo"), Vec::<Target>::new());
}

#[test]
fn git_bundle_and_diff_output_are_targets() {
    assert_eq!(write_targets("git bundle create /w2/f HEAD"), vec![p("/w2/f")]);
    assert_eq!(write_targets("git bundle verify /w2/f"), Vec::<Target>::new());
    assert_eq!(write_targets("git diff --output=/w2/f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("git diff --output /w2/f HEAD"), vec![p("/w2/f")]);
    assert_eq!(write_targets("git diff HEAD /w2/f"), Vec::<Target>::new());
    assert_eq!(write_targets("git log --output=/w2/f"), vec![p("/w2/f")]);
    assert_eq!(write_targets("git -C /w1 diff --output f"), vec![p("f"), pg("/w1")]);
}

#[test]
fn cd_home_relative_resolves_like_absolute() {
    let home = env::var("HOME").unwrap_or_default();
    if home.is_empty() {
        return;
    }
    assert_eq!(write_targets("cd ~/w1 && echo x > f"), vec![p(&format!("{home}/w1/f"))]);
    assert_eq!(
        write_targets("cd ~/w1 && git add src/a.rs"),
        vec![p(&format!("{home}/w1/src/a.rs")), pg(&format!("{home}/w1"))]
    );
    assert_eq!(write_targets("cd ~ && rm f"), vec![p(&format!("{home}/f"))]);
    assert_eq!(write_targets("cd ~/w1 && cd ../w2 && rm f"), vec![d("f")]);
    assert_eq!(write_targets("cd ~other/w1 && rm f"), vec![d("f")]);
}

#[test]
fn git_env_targets() {
    // FR-189-25 第 3 點：pushd /w2 絕對路徑取代 git 執行目錄；
    // cd <主> && git -C <w1> status 只看 w1（子命令之前的 -C）。
    assert_eq!(write_targets("pushd /w2 && git status"), vec![pg("/w2")]);
    assert_eq!(write_targets("cd /w1 && git -C /w2 status"), vec![pg("/w2")]);
    // FR-189-25 第 4 點：已知固定值變數展開；未知變數不產生目標（唯讀 git 照常執行）。
    let home = env::var("HOME").unwrap_or_default();
    if !home.is_empty() {
        assert_eq!(write_targets(&format!("D={home}; git -C \"$D\" status")), vec![pg(&home)]);
        assert_eq!(write_targets("cd \"$X\" && git status"), Vec::<Target>::new());
        assert_eq!(write_targets("git -C \"$(pwd)\" log"), Vec::<Target>::new());
        assert_eq!(write_targets("git -C \"$X\" status"), Vec::<Target>::new());
    }
    // 命令前 export GIT_DIR= 持續影響後續 git 命令。
    assert_eq!(write_targets("export GIT_DIR=/w2/.git; git log"), vec![pg("/w2/.git")]);
    // FR-189-25 第 5 點：$HOME / ${HOME} 檔案寫入目標展開，不再因「無法確定」而 fail-closed。
    assert_eq!(
        write_targets(&format!("echo x > \"{home}/out\"")),
        vec![p(&format!("{home}/out"))]
    );
}
