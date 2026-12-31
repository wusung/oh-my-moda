use super::*;
use tempfile::TempDir;

fn tempdir(tag: &str) -> TempDir {
    tempfile::Builder::new()
        .prefix(&format!("ommd-d016-{tag}-"))
        .tempdir()
        .expect("create temp dir")
}

fn home_fixture(base: &Path) -> PathBuf {
    let home = base.join("home");
    fs::create_dir_all(&home).unwrap();
    home
}

fn expected_dir(home: &Path, root: &Path) -> PathBuf {
    home.join(".claude")
        .join("projects")
        .join(project_key_for(&root.canonicalize().unwrap()))
        .join("memory")
}

#[test]
fn repo_root_and_subdir_resolve_to_same_memory_dir() {
    let base = tempdir("repo");
    let repo = base.path().join("repo");
    let nested = repo.join("a/b/c");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir_all(repo.join(".git")).unwrap();
    let home = home_fixture(base.path());

    let from_root = memory_dir_for(&repo, &home).unwrap();
    let from_sub = memory_dir_for(&nested, &home).unwrap();
    assert_eq!(from_root, from_sub);
    assert_eq!(from_root, expected_dir(&home, &repo));
}

#[test]
fn linked_worktree_shares_main_repo_memory_dir() {
    let base = tempdir("wt");
    let main_repo = base.path().join("main");
    let worktree = base.path().join("wt-linked");
    let gitdir = main_repo.join(".git").join("worktrees").join("linked");
    fs::create_dir_all(&gitdir).unwrap();
    // commondir is relative to the worktree gitdir: resolves to main/.git
    fs::write(gitdir.join("commondir"), "../..\n").unwrap();
    fs::create_dir_all(&worktree).unwrap();
    fs::write(gitdir.join("gitdir"), format!("{}\n", worktree.join(".git").display())).unwrap();
    fs::write(
        worktree.join(".git"),
        format!("gitdir: {}\n", gitdir.display()),
    )
    .unwrap();
    let cwd = worktree.join("sub/dir");
    fs::create_dir_all(&cwd).unwrap();
    let home = home_fixture(base.path());

    assert_eq!(
        memory_dir_for(&cwd, &home).unwrap(),
        expected_dir(&home, &main_repo)
    );
    assert_eq!(
        memory_dir_for(&worktree, &home).unwrap(),
        memory_dir_for(&main_repo, &home).unwrap()
    );
}

#[test]
fn worktree_gitfile_with_relative_paths_resolves_to_main_repo() {
    let base = tempdir("wt-rel");
    let main_repo = base.path().join("repo");
    let gitdir = main_repo.join(".git").join("worktrees").join("linked");
    let worktree = base.path().join("wt-rel");
    fs::create_dir_all(main_repo.join(".git")).unwrap();
    fs::create_dir_all(&gitdir).unwrap();
    fs::create_dir_all(&worktree).unwrap();
    fs::write(gitdir.join("commondir"), "../..\n").unwrap();
    // 兩個指標都用相對路徑
    fs::write(gitdir.join("gitdir"), "../../../../wt-rel/.git\n").unwrap();
    fs::write(worktree.join(".git"), "gitdir: ../repo/.git/worktrees/linked\n").unwrap();
    let home = home_fixture(base.path());

    assert_eq!(
        memory_dir_for(&worktree, &home).unwrap(),
        expected_dir(&home, &main_repo)
    );
}

#[test]
fn non_git_directory_derives_from_cwd() {
    let base = tempdir("nogit");
    let nested = base.path().join("x/y");
    fs::create_dir_all(&nested).unwrap();
    let home = home_fixture(base.path());

    assert_eq!(
        memory_dir_for(&nested, &home).unwrap(),
        expected_dir(&home, &nested)
    );
}

#[test]
fn gitfile_without_gitdir_line_falls_back_to_holding_dir() {
    let base = tempdir("broken-gitfile");
    let holder = base.path().join("proj");
    let nested = holder.join("sub");
    fs::create_dir_all(&nested).unwrap();
    fs::write(holder.join(".git"), "not-a-gitdir-line\n").unwrap();
    let home = home_fixture(base.path());

    assert_eq!(
        memory_dir_for(&holder, &home).unwrap(),
        expected_dir(&home, &holder)
    );
    assert_eq!(
        memory_dir_for(&nested, &home).unwrap(),
        expected_dir(&home, &holder)
    );
}

#[test]
fn gitfile_with_missing_commondir_falls_back_to_holding_dir() {
    let base = tempdir("no-commondir");
    let holder = base.path().join("linked");
    let gitdir = base.path().join("gitdir-no-commondir"); // valid dir, no commondir inside
    fs::create_dir_all(&holder).unwrap();
    fs::create_dir_all(&gitdir).unwrap();
    fs::write(
        holder.join(".git"),
        format!("gitdir: {}\n", gitdir.display()),
    )
    .unwrap();
    let home = home_fixture(base.path());

    assert_eq!(
        memory_dir_for(&holder, &home).unwrap(),
        expected_dir(&home, &holder)
    );
}

#[test]
fn gitfile_with_unresolvable_gitdir_falls_back_to_holding_dir() {
    let base = tempdir("bad-gitdir");
    let holder = base.path().join("linked");
    fs::create_dir_all(&holder).unwrap();
    fs::write(
        holder.join(".git"),
        format!("gitdir: {}\n", base.path().join("does-not-exist").display()),
    )
    .unwrap();
    let home = home_fixture(base.path());

    assert_eq!(
        memory_dir_for(&holder, &home).unwrap(),
        expected_dir(&home, &holder)
    );
}

#[test]
fn gitfile_with_empty_commondir_falls_back_to_holding_dir() {
    let base = tempdir("empty-commondir");
    let holder = base.path().join("linked");
    let gitdir = base.path().join("gitdir-empty");
    fs::create_dir_all(&holder).unwrap();
    fs::create_dir_all(&gitdir).unwrap();
    fs::write(gitdir.join("commondir"), "\n").unwrap();
    fs::write(
        holder.join(".git"),
        format!("gitdir: {}\n", gitdir.display()),
    )
    .unwrap();
    let home = home_fixture(base.path());

    assert_eq!(
        memory_dir_for(&holder, &home).unwrap(),
        expected_dir(&home, &holder)
    );
}

#[test]
fn project_key_encoding_matches_cli_project_key_for() {
    assert_eq!(
        project_key_for(Path::new("/home/ubuntu/Workspace/oh-my-moda")),
        "-home-ubuntu-Workspace-oh-my-moda"
    );
    assert_eq!(project_key_for(Path::new("/tmp/a.b_c/d e")), "-tmp-a-b-c-d-e");
    assert_eq!(project_key_for(Path::new("/")), "-");
}

#[test]
fn empty_home_yields_none() {
    let base = tempdir("nohome");
    let cwd = base.path().join("x");
    fs::create_dir_all(&cwd).unwrap();
    assert_eq!(memory_dir_for(&cwd, Path::new("")), None);
}

#[test]
fn ommd_memory_dir_override_wins() {
    let prev = std::env::var(MEMORY_DIR_ENV).ok();
    // edition 2024: env mutation is unsafe.
    unsafe { std::env::set_var(MEMORY_DIR_ENV, "/tmp/ommd-d016-override") };
    let tool = MemoryTool::from_env();
    unsafe {
        match &prev {
            Some(v) => std::env::set_var(MEMORY_DIR_ENV, v),
            None => std::env::remove_var(MEMORY_DIR_ENV),
        }
    }
    assert_eq!(
        tool.memory_dir.as_deref(),
        Some(Path::new("/tmp/ommd-d016-override"))
    );
}
