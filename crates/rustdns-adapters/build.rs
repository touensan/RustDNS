// Compile only the pinned plugin sources into the binary. Never load PHP from the web root.
use std::{env, fs, path::PathBuf};
fn main() {
    println!("cargo:rerun-if-changed=plugins");
    let mut source = String::from("<?php\n");
    let mut paths: Vec<PathBuf> = [
        "DnsInterface",
        "CertInterface",
        "DnsHelper",
        "CertHelper",
        "acme/ACME_Exception",
        "acme/ACMEv2",
        "acme/ACMECert",
        "acme/ResumableOrderKey",
        "acme/UsesResumableOrderKey",
    ]
    .iter()
    .map(|name| PathBuf::from(format!("plugins/{name}.php")))
    .collect();
    for dir in ["client", "dns", "cert"] {
        let mut files: Vec<_> = fs::read_dir(format!("plugins/{dir}"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|f| f.extension().is_some_and(|x| x == "php"))
            .collect();
        files.sort();
        paths.extend(files);
    }
    for file in paths {
        let code = fs::read_to_string(&file).unwrap();
        let (namespace, body) = code
            .trim_start_matches('\u{feff}')
            .strip_prefix("<?php")
            .unwrap()
            .trim_start()
            .split_once(';')
            .unwrap();
        assert!(namespace.starts_with("namespace app\\lib"));
        source.push_str(&format!("{namespace} {{\n{body}\n}}\n"));
    }
    let bridge = fs::read_to_string("plugins/bridge.php").unwrap();
    source.push_str(bridge.strip_prefix("<?php").unwrap());
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("plugins.php"),
        source,
    )
    .unwrap();
}
