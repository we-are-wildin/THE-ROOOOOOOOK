fn main() {
    // Stick the rook icon onto the .exe (only does anything when targeting Windows).
    let _ = embed_resource::compile("icon.rc", embed_resource::NONE);
    println!("cargo:rerun-if-changed=icon.rc");
    println!("cargo:rerun-if-changed=assets/icon.ico");
}
