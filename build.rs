fn main() {
    let _ = embed_resource::compile("resources/rdpdock.rc", embed_resource::NONE);
    println!("cargo:rerun-if-changed=resources/rdpdock.rc");
    println!("cargo:rerun-if-changed=resources/rdpdock.manifest");
    println!("cargo:rerun-if-changed=assets/rdpdock.ico");
}
