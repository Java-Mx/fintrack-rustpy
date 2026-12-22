use std::{
    env,
    path::{Path, PathBuf},
    process::Command,
};

fn main() {
    println!("cargo:rerun-if-changed=packaging/windows/fintrack.rc");
    println!("cargo:rerun-if-changed=packaging/windows/assets/fintrack-midnight.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let rc_path = manifest_dir.join("packaging/windows/fintrack.rc");
    let ico_path = manifest_dir.join("packaging/windows/assets/fintrack-midnight.ico");
    if !rc_path.exists() || !ico_path.exists() {
        println!(
            "cargo:warning=Skipping Windows resource embedding because {} or {} is missing",
            rc_path.display(),
            ico_path.display()
        );
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if target_env == "gnu" {
        let obj_path = out_dir.join("fintrack_res.o");
        let status = Command::new("windres")
            .arg("-O")
            .arg("coff")
            .arg("-I")
            .arg(manifest_dir.join("packaging/windows"))
            .arg(&rc_path)
            .arg(&obj_path)
            .status()
            .expect("failed to invoke windres to compile Windows resources");
        assert!(status.success(), "windres failed with status {status}");
        println!("cargo:rustc-link-arg={}", obj_path.display());
    } else if target_env == "msvc" {
        let res_path = out_dir.join("fintrack.res");
        let rc_bin = find_msvc_rc().unwrap_or_else(|| PathBuf::from("rc.exe"));
        let status = Command::new(&rc_bin)
            .arg("/nologo")
            .arg("/I")
            .arg(manifest_dir.join("packaging/windows"))
            .arg("/fo")
            .arg(&res_path)
            .arg(&rc_path)
            .status()
            .unwrap_or_else(|e| {
                panic!(
                    "failed to invoke {} for Windows resources: {e}",
                    rc_bin.display()
                )
            });
        assert!(status.success(), "rc.exe failed with status {status}");
        println!("cargo:rustc-link-arg={}", res_path.display());
    }
}

fn find_msvc_rc() -> Option<PathBuf> {
    if let Ok(path_var) = env::var("PATH") {
        for dir in env::split_paths(&path_var) {
            let candidate = dir.join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = std::fs::read_dir(kits) {
        let mut versions: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        versions.reverse();
        for ver in versions {
            let candidate = ver.join("x64").join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}
