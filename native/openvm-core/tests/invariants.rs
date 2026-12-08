use openvm_core::{CreateSession, manager::shell_quote, skill};
#[test]
fn rejects_unbounded_memory_and_lifetimes() {
    let mut c = CreateSession::default();
    assert!(c.validate().is_ok());
    c.memory_mib = 128;
    assert!(c.validate().is_err());
    c.memory_mib = 1024;
    c.idle_memory_mib = 2048;
    assert!(c.validate().is_err());
    c.idle_memory_mib = 512;
    c.ttl_seconds = 0;
    assert!(c.validate().is_err());
}
#[test]
fn shell_quotes_are_literal_and_do_not_invoke_the_host_shell() {
    assert_eq!(shell_quote("a'b; $(whoami)"), "'a'\"'\"'b; $(whoami)'");
}
#[test]
fn installer_preserves_an_unmanaged_existing_skill() {
    let root = std::env::temp_dir().join(format!("openvm-skill-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("SKILL.md"), "user content").unwrap();
    let result = skill::install_at(&root, &std::env::current_exe().unwrap());
    assert!(result.is_err());
    assert_eq!(
        std::fs::read_to_string(root.join("SKILL.md")).unwrap(),
        "user content"
    );
    std::fs::remove_dir_all(root).unwrap();
}
