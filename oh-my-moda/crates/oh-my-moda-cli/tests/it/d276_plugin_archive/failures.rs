//! 任何一步失敗：結束碼 1、安裝紀錄不變、原有版本仍能使用、沒有殘留。

use super::*;

/// 不合法的外掛內容。
fn broken() -> Vec<(&'static str, Vec<u8>)> {
    let skill = "---\nname: tool\ndescription: BROKEN\n---\nbody";
    let hooks = r#"{"hooks":{"PreToolUse":"not an array"}}"#;
    let outside = r#"{"name":"demo","skills":["./missing"]}"#;
    vec![
        ("不是 zip", b"not a zip".to_vec()),
        ("截斷的 zip", plugin_zip("demo", "BROKEN")[..60].to_vec()),
        ("沒有技能", zip_of(&[("README.md", "hello")], &[])),
        ("PreToolUse 格式錯誤", zip_of(&[("skills/tool/SKILL.md", skill), ("hooks/hooks.json", hooks)], &[])),
        ("清單的技能目錄不存在", zip_of(&[("skills/tool/SKILL.md", skill), (".claude-plugin/plugin.json", outside)], &[])),
        ("經由符號連結寫到外面", zip_of(&[("link/evil.txt", "x"), ("skills/tool/SKILL.md", skill)], &[("link", "/tmp")])),
    ]
}

/// 安裝失敗，而且除了錯誤訊息之外什麼都沒有改變。
fn assert_rejected(env: &Env, source: &str, code: &str, case: &str) {
    let (registry, archives) = (env.registry(), env.archives());
    let run = env.install(source).code(1);
    assert!(run.stderr.contains(code), "{case}：{}", run.stderr);
    assert!(!run.stderr.contains(".staging"), "{case}：訊息不應出現暫存路徑\n{}", run.stderr);
    assert!(!run.stdout.contains("已安裝"), "{case}：{}", run.stdout);
    assert_eq!((env.registry(), env.archives()), (registry, archives), "{case}");
    env.assert_clean(case);
}

#[test]
fn failed_first_install_leaves_nothing() {
    let env = Env::new();
    assert_rejected(&env, &env.stub.url("/none.zip"), "PLG_INSTALL_DOWNLOAD", "404");
    assert_rejected(&env, "http://127.0.0.1:1/x.zip", "PLG_INSTALL_DOWNLOAD", "連不上");
    for (case, bytes) in broken() {
        env.stub.serve("/bad.zip", bytes.clone());
        assert_rejected(&env, &env.stub.url("/bad.zip"), "PLG_INSTALL_VALIDATE_DOWNLOAD", case);
        assert_rejected(&env, &env.zip("bad.zip", &bytes), "PLG_INSTALL_VALIDATE_PATH", case);
    }
    assert_eq!((env.registry(), env.archives().len()), (None, 0));
    let list = env.ommd(&["plugin", "list"]).code(0);
    assert!(!list.stdout.contains(".zip"), "{}", list.stdout);

    // 對照：同一個位置換成正確的內容就能安裝。
    env.stub.serve("/bad.zip", plugin_zip("demo", "MARK-FIXED"));
    env.install(&env.stub.url("/bad.zip")).code(0);
    let list = env.ommd(&["plugin", "list"]).code(0);
    assert!(list.stdout.contains("/bad.zip"), "{}", list.stdout);
    assert!(env.session().contains("MARK-FIXED"));
}

/// 成功的重裝會取代舊版，見 `reinstalling_the_same_source_replaces_it`。
#[test]
fn failed_reinstall_keeps_the_old_version() {
    let env = Env::new();
    let url = env.stub.url("/demo.zip");
    env.stub.serve("/demo.zip", plugin_zip("web", "OLD-URL"));
    env.install(&url).code(0);
    let zip = env.zip("demo.zip", &plugin_zip("file", "OLD-LOCAL"));
    env.install(&zip).code(0);

    for (case, bytes) in broken() {
        env.stub.serve("/demo.zip", bytes.clone());
        env.zip("demo.zip", &bytes);
        assert_rejected(&env, &url, "PLG_INSTALL_VALIDATE_DOWNLOAD", case);
        assert_rejected(&env, &zip, "PLG_INSTALL_VALIDATE_PATH", case);
    }
    env.stub.remove("/demo.zip");
    assert_rejected(&env, &url, "PLG_INSTALL_DOWNLOAD", "404");
    let request = env.session();
    assert!(request.contains("OLD-URL") && request.contains("OLD-LOCAL"), "{request}");
    assert!(!request.contains("BROKEN"), "{request}");
}

/// 新版已換入，但安裝紀錄寫不進去：換回舊版；第一次安裝則移除。
#[test]
fn unwritable_registry_rolls_back() {
    let env = Env::new();
    let zip = env.zip("demo.zip", &plugin_zip("demo", "OLD-VERSION"));
    env.install(&zip).code(0);
    // 暫存檔的位置是目錄，安裝紀錄寫不進去。
    let blocker = env.plugins().join("registry.json.tmp");
    fs::create_dir(&blocker).unwrap();
    env.zip("demo.zip", &plugin_zip("demo", "NEW-VERSION"));
    assert_rejected(&env, &zip, "PLG_INSTALL_REGISTRY_WRITE", "重裝");
    let other = env.zip("other.zip", &plugin_zip("other", "OTHER-PLUGIN"));
    assert_rejected(&env, &other, "PLG_INSTALL_REGISTRY_WRITE", "第一次安裝");
    let request = env.session();
    assert!(request.contains("OLD-VERSION") && !request.contains("NEW-VERSION"), "{request}");

    // 對照：排除障礙後同一個指令會換成新版。
    fs::remove_dir(&blocker).unwrap();
    env.install(&zip).code(0);
    let request = env.session();
    assert!(request.contains("NEW-VERSION") && !request.contains("OLD-VERSION"), "{request}");
}

/// 安裝紀錄損壞時不得覆寫，否則其他外掛的紀錄會消失。
#[test]
fn damaged_registry_is_left_alone() {
    let env = Env::new();
    env.s.put("home/.ommd/plugins/registry.json", "{not json");
    let zip = env.zip("demo.zip", &plugin_zip("demo", "MARK"));
    assert_rejected(&env, &zip, "PLG_INSTALL_REGISTRY_READ", "損壞的安裝紀錄");
}

/// D-329：安裝紀錄在安裝過程中被 install 命令損壞時，寫入前重讀應攔截並還原舊版。
#[test]
fn registry_damaged_by_the_install_command_rolls_back() {
    let env = Env::new();
    let zip = env.zip("demo.zip", &plugin_zip("demo", "OLD-VERSION"));
    env.stub.serve("/demo.zip", plugin_zip("demo", "OLD-VERSION"));
    let url = env.stub.url("/demo.zip");
    env.install(&url).code(0);
    let before = env.registry();

    // 同一個 zip 路徑換成 NEW-VERSION，install 命令把紀錄寫成 {broken
    let registry_path = env.s.root.join("home/.ommd/plugins/registry.json");
    let command = serde_json::to_string(&format!("echo '{{broken' > {}", registry_path.display())).unwrap();
    let new_zip = zip_of(
        &[(
            "skills/demo/SKILL.md",
            &format!("---\nname: demo\ndescription: d\ninstall: {command}\n---\nbody"),
        )],
        &[],
    );
    env.stub.serve("/demo.zip", new_zip.clone());
    env.zip("demo.zip", &new_zip);

    let run = env.install(&url).code(1);
    assert!(
        run.stderr.contains("PLG_INSTALL_REGISTRY_READ"),
        "{}",
        run.stderr
    );
    assert_eq!(env.registry().as_deref(), Some("{broken"), "registry 應仍是 {{broken\n{}", run.all());

    // 把原本的紀錄內容寫回後開新會話：含 OLD-VERSION、不含 NEW-VERSION，assert_clean 通過
    env.s.put("home/.ommd/plugins/registry.json", before.as_deref().unwrap_or(""));
    let request = env.session();
    assert!(request.contains("OLD-VERSION"), "{request}");
    assert!(!request.contains("NEW-VERSION"), "{request}");
    env.assert_clean("重裝失敗後");

    // 對照：命令改成 true 時會換成 NEW-VERSION
    env.s.put("home/.ommd/plugins/registry.json", before.as_deref().unwrap_or(""));
    let true_zip = zip_of(
        &[(
            "skills/demo/SKILL.md",
            "---\nname: demo\ndescription: d\ninstall: true\n---\nbody",
        )],
        &[],
    );
    env.stub.serve("/demo.zip", true_zip.clone());
    env.zip("demo.zip", &true_zip);
    env.install(&url).code(0);
    let request = env.session();
    assert!(request.contains("NEW-VERSION"), "{request}");
    assert!(!request.contains("OLD-VERSION"), "{request}");
}

/// `archive` 是連到別處的符號連結時不寫入。
#[test]
fn linked_archive_directory_is_refused() {
    let env = Env::new();
    fs::create_dir(env.s.root.join("elsewhere")).unwrap();
    fs::create_dir_all(env.plugins()).unwrap();
    let link = env.plugins().join("archive");
    std::os::unix::fs::symlink(env.s.root.join("elsewhere"), &link).unwrap();
    let zip = env.zip("demo.zip", &plugin_zip("demo", "MARK"));
    assert_rejected(&env, &zip, "PLG_INSTALL_ARCHIVE_PLACE", "符號連結");
    assert_eq!(fs::read_dir(env.s.root.join("elsewhere")).unwrap().count(), 0);
    // 對照：移除連結後可以安裝。
    fs::remove_file(&link).unwrap();
    env.install(&zip).code(0);
    assert_eq!(env.archives().len(), 1);
}
