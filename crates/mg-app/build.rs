// The version both exes show, shared through mg-app.
fn main() {
    println!("cargo:rerun-if-env-changed=MONITOR_GOBLOON_VERSION");
    println!("cargo:rustc-env=MONITOR_GOBLOON_VERSION={}", version());
}

include!("../../tools/version.rs");
