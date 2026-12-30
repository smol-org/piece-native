// The Pro icons sit next to a checkout of this repo, but not next to the copy cargo fetches for a
// git dependency. An app that uses one sets PIECE_ICONS_DIR in its .cargo/config.toml.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=PIECE_ICONS_DIR");
    if std::env::var_os("PIECE_ICONS_DIR").is_none() {
        println!("cargo:rustc-env=PIECE_ICONS_DIR=../../../piece-icons");
    }
}
