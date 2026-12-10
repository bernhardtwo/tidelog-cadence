use cadence_core::version::{VERSION, Version, version_string};

#[test]
fn the_version_string_matches_the_package_version() {
    assert_eq!(version_string(), env!("CARGO_PKG_VERSION"));
}

#[test]
fn version_components_agree_with_the_version_string() {
    let expected = format!("{}.{}.{}", VERSION.major, VERSION.minor, VERSION.patch);

    assert_eq!(expected, version_string());
    assert_eq!(VERSION.to_string(), version_string());
}

#[test]
fn versions_compare_by_their_components() {
    assert_eq!(VERSION, VERSION);
    assert_eq!(Version::new(0, 1, 0), Version::new(0, 1, 0));
    assert_ne!(Version::new(0, 1, 0), Version::new(0, 1, 1));
    assert!(Version::new(0, 1, 0) < Version::new(0, 2, 0));
    assert!(Version::new(1, 0, 0) > Version::new(0, 9, 9));
}
