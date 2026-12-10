use std::fs;
use std::path::{Path, PathBuf};

use cadence_host::{BUNDLE_ID, Profile, ProfileError, StoreError};

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn the_profile_flag_wins_over_the_default() {
    let unused = || Err::<PathBuf, _>(ProfileError::NoDataDirectory);
    let profile = Profile::from_args(args(&["app", "--profile", "/tmp/x"]), unused).unwrap();
    assert_eq!(profile.root(), Path::new("/tmp/x"));
    let profile = Profile::from_args(args(&["app", "--profile=/tmp/y"]), unused).unwrap();
    assert_eq!(profile.root(), Path::new("/tmp/y"));
    assert!(matches!(
        Profile::from_args(args(&["app", "--profile"]), unused),
        Err(ProfileError::MissingProfileValue)
    ));
    assert!(matches!(
        Profile::from_args(args(&["app", "--profile="]), unused),
        Err(ProfileError::MissingProfileValue)
    ));
    let profile = Profile::from_args(args(&["app"]), || Ok(PathBuf::from("/d"))).unwrap();
    assert_eq!(profile.root(), Path::new("/d"));
}

#[test]
fn the_default_profile_is_the_platform_data_directory() {
    let root = Profile::default_root().unwrap();
    assert!(root.ends_with(BUNDLE_ID), "{}", root.display());
    if cfg!(target_os = "macos") {
        assert!(
            root.to_string_lossy()
                .contains("Library/Application Support")
        );
    }
    if cfg!(target_os = "linux") {
        assert!(!root.to_string_lossy().contains("Library"));
    }
}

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
