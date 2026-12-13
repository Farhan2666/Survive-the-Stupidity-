//! Prepare original PNGs at build time, then embed them in the native client.
use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-env-changed=STS_PYTHON");
    for path in [
        "../tools/prepare_character_assets.py",
        "../tools/prepare_directional_walks.py",
        "../tools/avatar_rework_candidate.py",
        "../tools/avatar_rework_polish.py",
        "../tools/requirements-avatar-art.txt",
        "../tools/prepare_audio_assets.py",
        "tools/prepare_combat_assets.py",
        "tools/prepare_shared_assets.py",
        "tools/prepare_arena_assets.py",
        "tools/prepare_enemy_assets.py",
        "../assets/archives/STS_Enemy_Asset_Pack_V2.zip.part01",
        "../assets/archives/STS_Enemy_Asset_Pack_V2.zip.part02",
        "../assets/archives/STS_Enemy_Asset_Pack_V2.zip.part03",
        "../assets/archives/STS_Enemy_Asset_Pack_V2.zip.part04",
        "../assets/archives/STS_Enemy_Asset_Pack_V2.zip.part05",
        "../assets/archives/STS_Enemy_Asset_Pack_V2.zip.part06",
        "../assets/archives/STS_Enemy_Asset_Pack_V2.zip.part07",
        "../assets/archives/STS_Enemy_Asset_Pack_V2.zip.part08",
        "../assets/archives/STS_Enemy_Asset_Pack_V2.zip.part09",
        "src/arena_footprints.rs",
        "../assets/archives/STS_Open_Arena_Asset_Pack_v2.zip.part01",
        "../assets/archives/STS_Open_Arena_Asset_Pack_v2.zip.part02",
        "../assets/archives/STS_Open_Arena_Asset_Pack_v2.zip.part03",
        "../assets/archives/STS_Open_Arena_Asset_Pack_v2.zip.part04",
        "../assets/archives/STS_Open_Arena_Asset_Pack_v2.zip.part05",
        "../assets/archives/STS_Open_Arena_Asset_Pack_v2.zip.part06",
        "../assets/archives/STS_Open_Arena_Asset_Pack_v2.zip.part07",
        "../assets/new_asset_packs.json",
        "../assets/archives/STS_Shared_Skill_VFX_v1.zip",
        "../assets/archives/STS_Asset_Batch_04.zip",
        "../assets/archives/STS_Asset_Batch_05.zip",
        "../assets/archives/STS_Asset_Batch_06.zip",
        "../assets/manifest.json",
        "../assets/archives/STS_Asset_Batch_01.zip",
        "../assets/archives/STS_Asset_Batch_03.zip.part01",
        "../assets/archives/STS_Asset_Batch_03.zip.part02",
        "../assets/archives/STS_Asset_Batch_03.zip.part03",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    // The headless deterministic core must not depend on Python or image assets.
    if env::var_os("CARGO_FEATURE_CLIENT").is_none() {
        return;
    }
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let script = root.join("../tools/prepare_character_assets.py");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let python = env::var_os("STS_PYTHON").unwrap_or_else(|| {
        if cfg!(windows) { "python".into() } else { "python3".into() }
    });
    let status = Command::new(&python)
        .arg(script).arg("--output").arg(&out)
        .status().expect("Python 3 is required to prepare original STS assets; set STS_PYTHON if needed");
    assert!(status.success(), "Original STS asset validation failed");
    let status=Command::new(&python).arg(root.join("../tools/prepare_audio_assets.py"))
        .arg("--output").arg(&out).status().expect("Audio asset generation failed to start");
    assert!(status.success(),"Original STS audio generation failed");
    let status=Command::new(&python).arg(root.join("tools/prepare_combat_assets.py"))
        .arg("--output").arg(&out).status().expect("Combat atlas generation failed to start");
    assert!(status.success(),"Combat atlas generation or validation failed");
    let status=Command::new(&python).arg(root.join("tools/prepare_shared_assets.py"))
        .arg("--output").arg(&out).status().expect("Shared asset preparation failed to start");
    assert!(status.success(),"Shared asset validation failed");
    let status=Command::new(&python).arg(root.join("tools/prepare_arena_assets.py"))
        .arg("--output").arg(&out).status().expect("Arena asset preparation failed to start");
    assert!(status.success(),"XL arena asset validation failed");
    let status=Command::new(&python).arg(root.join("tools/prepare_enemy_assets.py"))
        .arg("--output").arg(&out).status().expect("Enemy V2 preparation failed to start");
    assert!(status.success(),"Enemy V2 asset validation failed");
}
