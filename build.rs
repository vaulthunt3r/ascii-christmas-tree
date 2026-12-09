// Links the icon, version information, the screen saver name (string 1)
// and the manifest into AsciiReef.exe (shipped as AsciiReef.scr).

fn main() {
    println!("cargo:rerun-if-changed=res/AsciiReef.rc");
    println!("cargo:rerun-if-changed=res/AsciiReef.ico");
    println!("cargo:rerun-if-changed=res/AsciiReef.manifest");
    println!("cargo:rerun-if-changed=res/ChristmasTree.rc");
    println!("cargo:rerun-if-changed=res/ChristmasTree.ico");
    println!("cargo:rerun-if-changed=res/ChristmasTree.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let version = std::env::var("CARGO_PKG_VERSION").unwrap();
    let mut parts: Vec<u32> = version.split(['.', '-', '+']).take(3).map(|p| p.parse().unwrap_or(0)).collect();
    parts.resize(4, 0);
    let num = format!("VERSION_NUM={},{},{},{}", parts[0], parts[1], parts[2], parts[3]);
    let text = format!("VERSION_STR={version}");
    for binary in ["AsciiReef", "ChristmasTree"] {
        embed_resource::compile_for(format!("res/{binary}.rc"), [binary], [&num, &text]).manifest_required().unwrap();
    }
}
