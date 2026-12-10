use std::fs;

use cadence_host::{Profile, ProfileStores as _, StoreError};

#[test]
fn a_module_store_lives_under_modules_and_its_id() {
    let dir = tempfile::tempdir().unwrap();
    let store = Profile::new(dir.path()).module_store("alpha");
    let written = store.write("notes/a.txt", b"hi").unwrap();
    assert_eq!(written, dir.path().join("modules/alpha/notes/a.txt"));
    assert_eq!(store.read("notes/a.txt").unwrap(), b"hi");
    assert!(store.exists("notes/a.txt").unwrap());
    assert_eq!(store.list("notes").unwrap(), vec!["a.txt"]);
    store.remove("notes/a.txt").unwrap();
    assert!(!store.exists("notes/a.txt").unwrap());
}

#[test]
fn a_missing_file_reads_as_none() {
    let dir = tempfile::tempdir().unwrap();
    let store = Profile::new(dir.path()).module_store("alpha");
    assert_eq!(store.read_optional("nope.json").unwrap(), None);
    assert_eq!(store.list("nothing").unwrap(), Vec::<String>::new());
    assert!(matches!(
        store.read("nope.json"),
        Err(StoreError::Io { .. })
    ));
}

#[test]
fn json_round_trips_through_the_store() {
    let dir = tempfile::tempdir().unwrap();
    let store = Profile::new(dir.path()).module_store("alpha");
    store.write_json("state.json", &vec![1, 2, 3]).unwrap();
    let back: Option<Vec<i32>> = store.read_json("state.json").unwrap();
    assert_eq!(back, Some(vec![1, 2, 3]));
    let leftovers: Vec<_> = fs::read_dir(store.root())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(leftovers, vec!["state.json"]);
}

#[test]
fn a_module_store_rejects_escapes() {
    let dir = tempfile::tempdir().unwrap();
    let store = Profile::new(dir.path()).module_store("alpha");
    for bad in ["../beta/x", "/etc/passwd", "a/../../x", "", "./x"] {
        assert!(
            matches!(store.write(bad, b"x"), Err(StoreError::Escape(_))),
            "{bad}"
        );
        assert!(
            matches!(store.read(bad), Err(StoreError::Escape(_))),
            "{bad}"
        );
    }
}

#[cfg(unix)]
#[test]
fn a_module_store_rejects_symlink_escapes() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let store = Profile::new(dir.path()).module_store("alpha");
    fs::create_dir_all(store.root()).unwrap();
    std::os::unix::fs::symlink(outside.path(), store.root().join("link")).unwrap();
    assert!(matches!(
        store.write("link/x", b"x"),
        Err(StoreError::Escape(_))
    ));
    fs::write(outside.path().join("secret"), b"s").unwrap();
    assert!(matches!(
        store.read("link/secret"),
        Err(StoreError::Escape(_))
    ));
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 1);
}
