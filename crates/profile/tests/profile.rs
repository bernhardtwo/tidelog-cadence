#![allow(clippy::unwrap_used, reason = "test helpers fail loudly")]

use std::path::{Path, PathBuf};

use cadence_profile::{BUNDLE_ID, Profile, ProfileError};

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
