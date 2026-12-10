use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl Version {
    #[must_use]
    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

const fn component(text: &str) -> u32 {
    match u32::from_str_radix(text, 10) {
        Ok(value) => value,
        Err(_) => 0,
    }
}

pub const VERSION: Version = Version::new(
    component(env!("CARGO_PKG_VERSION_MAJOR")),
    component(env!("CARGO_PKG_VERSION_MINOR")),
    component(env!("CARGO_PKG_VERSION_PATCH")),
);

#[must_use]
pub const fn version_string() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
