use std::{env, fs, path::PathBuf};
fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=assets/letters");
    let mut code = String::from("pub static GLYPHS:&[(char,&str)]=&[\n");
    let mut files = fs::read_dir("assets/letters")
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect::<Vec<_>>();
    files.sort();
    for path in files {
        if path.extension().and_then(|s| s.to_str()) != Some("knot") {
            continue;
        }
        let name = path.file_stem().unwrap().to_str().unwrap();
        let c = match name {
            "punc_at" => '@',
            "punc_bang" => '!',
            "punc_colon" => ':',
            "punc_comma" => ',',
            "punc_hash" => '#',
            "punc_lparen" => '(',
            "punc_period" => '.',
            "punc_question" => '?',
            "punc_rparen" => ')',
            "punc_semicolon" => ';',
            _ => name
                .strip_prefix("lower_")
                .unwrap_or(name)
                .chars()
                .next()
                .unwrap(),
        };
        code.push_str(&format!("({c:?},include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"),\"/assets/letters/{name}.knot\"))),\n"));
    }
    code.push_str("];");
    fs::write(out.join("letters.rs"), code).unwrap();
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows"
        && env::var("CARGO_CFG_TARGET_ENV").unwrap() == "gnu"
    {
        println!("cargo:rerun-if-changed=assets/knotter.ico");
        let res = out.join("icon.o");
        let version = env!("CARGO_PKG_VERSION");
        let parts = version.replace('.', ",");
        let resource = format!(
            r#"1 ICON "assets/knotter.ico"
1 VERSIONINFO
FILEVERSION {parts},0
PRODUCTVERSION {parts},0
FILEOS 0x40004
FILETYPE 1
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "CompanyName", "Paul Loboda"
            VALUE "FileDescription", "Knotter RS Celtic knot editor"
            VALUE "FileVersion", "{version}"
            VALUE "ProductName", "Knotter RS"
            VALUE "ProductVersion", "{version}"
            VALUE "OriginalFilename", "knotter-rs.exe"
            VALUE "LegalCopyright", "GPL-3.0-or-later. Based on Knotter by Mattia Basaglia."
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#
        );
        fs::write(out.join("icon.rc"), resource).unwrap();
        let tool = env::var("WINDRES").unwrap_or_else(|_| {
            if cfg!(windows) {
                "windres".into()
            } else {
                "x86_64-w64-mingw32-windres".into()
            }
        });
        assert!(std::process::Command::new(tool)
            .arg(out.join("icon.rc"))
            .args(["-O", "coff", "-o"])
            .arg(&res)
            .status()
            .unwrap()
            .success());
        println!("cargo:rustc-link-arg={}", res.display());
    }
}
