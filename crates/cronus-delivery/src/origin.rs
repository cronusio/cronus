//! Where the releases come from, and whose signature they carry.

#[cfg(not(feature = "trial"))]
mod place {
    /// What an address in the list has to begin with: the releases of the product, and nothing else.
    pub const RELEASES: &str = "https://github.com/cronusio/cronus/releases/";
    /// The public half of the key the releases are signed with. There is none before the first
    /// release; until then no list is believed.
    pub const KEY: Option<&str> = None;
    pub const HTTPS_ONLY: bool = true;
}

/// A program made for a trial believes only what comes from the device it runs on.
#[cfg(feature = "trial")]
mod place {
    pub const RELEASES: &str = env!("CRONUS_TRIAL_RELEASES");
    pub const KEY: Option<&str> = Some(env!("CRONUS_TRIAL_KEY"));
    pub const HTTPS_ONLY: bool = false;

    const DEVICE: &[u8] = b"http://127.0.0.1:";
    const _: () = {
        let address = RELEASES.as_bytes();
        let mut at = 0;
        while at < DEVICE.len() {
            assert!(
                address[at] == DEVICE[at],
                "a trial takes its releases from this device"
            );
            at += 1;
        }
    };
}

pub use place::{HTTPS_ONLY, KEY, RELEASES};

/// The name the compiler has for what this program runs on, by which the list names the installers.
/// Nothing where Cronus has none yet.
pub const TARGET: Option<&str> = if cfg!(all(windows, target_arch = "x86_64")) {
    Some("x86_64-pc-windows-msvc")
} else {
    None
};
