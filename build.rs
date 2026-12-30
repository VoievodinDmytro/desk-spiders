//! Puts icon/spider.ico, the name, version and author of the program and its manifest into the exe as resources. No windres and no crates: the COFF object with the .rsrc section is written here.
use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=icon/spider.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let ico = fs::read("icon/spider.ico").expect("icon/spider.ico");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("icon.o");
    fs::write(
        &out,
        object(&ico, env::var("CARGO_CFG_TARGET_ARCH").as_deref().unwrap()),
    )
    .unwrap();
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}
fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

/// a block of the version resource: its length, the length of the value, is it text, the name, the value, the blocks inside
fn block(name: &str, value: &[u8], text: bool, inside: &[Vec<u8>]) -> Vec<u8> {
    let long = if text { value.len() / 2 } else { value.len() };
    let mut b = vec![0, 0];
    b.extend((long as u16).to_le_bytes());
    b.extend((text as u16).to_le_bytes());
    b.extend(wide(name));
    for part in std::iter::once(value).chain(inside.iter().map(|x| &x[..])) {
        b.resize((b.len() + 3) & !3, 0);
        b.extend(part);
    }
    let whole = (b.len() as u16).to_le_bytes();
    b[..2].copy_from_slice(&whole);
    b
}
fn wide(s: &str) -> Vec<u8> {
    s.encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}
fn number() -> [u16; 3] {
    ["MAJOR", "MINOR", "PATCH"].map(|p| {
        env::var(format!("CARGO_PKG_VERSION_{p}"))
            .unwrap()
            .parse()
            .unwrap()
    })
}
/// what Windows shows in the properties of the file
fn version() -> Vec<u8> {
    let [a, b, c] = number().map(u32::from);
    let mut fixed = Vec::new();
    let (high, low) = (a << 16 | b, c << 16);
    // signature, layout, file version, product version, mask, flags, Windows, program, the rest
    for x in [
        0xFEEF_04BD, 0x1_0000, high, low, high, low, 0x3F, 0, 0x4_0004, 1, 0, 0, 0,
    ] {
        fixed.extend(u32::to_le_bytes(x));
    }
    let v = format!("{a}.{b}.{c}");
    let words = [
        ("CompanyName", "VoievodinDmytro"),
        (
            "FileDescription",
            "Desk Spiders, desktop pets made of characters",
        ),
        ("FileVersion", &v),
        ("InternalName", "desk-spiders"),
        (
            "LegalCopyright",
            "VoievodinDmytro, MIT License, https://github.com/VoievodinDmytro/desk-spiders",
        ),
        ("OriginalFilename", "desk-spiders.exe"),
        ("ProductName", "Desk Spiders"),
        ("ProductVersion", &v),
    ]
    .map(|(k, w)| block(k, &wide(w), true, &[]));
    let table = block("040904B0", &[], true, &words);
    let tongue = block("Translation", &[0x09, 0x04, 0xB0, 0x04], false, &[]);
    block(
        "VS_VERSION_INFO",
        &fixed,
        false,
        &[
            block("StringFileInfo", &[], true, &[table]),
            block("VarFileInfo", &[], true, &[tongue]),
        ],
    )
}
/// it asks for no rights beyond those of the one who starts it
fn manifest(arch: &str) -> String {
    let [a, b, c] = number();
    let cpu = match arch {
        "x86" => "x86",
        "aarch64" => "arm64",
        _ => "amd64",
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity type="win32" name="VoievodinDmytro.DeskSpiders" version="{a}.{b}.{c}.0" processorArchitecture="{cpu}"/>
  <description>Desk Spiders</description>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
    <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
  </requestedPrivileges></security></trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
    <supportedOS Id="{{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}}"/>
  </application></compatibility>
</assembly>
"#
    )
}

fn object(ico: &[u8], arch: &str) -> Vec<u8> {
    // the pictures become RT_ICON 1..n, the file's table with ids instead of offsets becomes RT_GROUP_ICON 1
    let n = u16_at(ico, 4) as usize;
    let mut group = ico[..6].to_vec();
    let mut data: Vec<&[u8]> = Vec::new();
    for i in 0..n {
        let e = &ico[6 + 16 * i..22 + 16 * i];
        let (len, at) = (u32_at(e, 8) as usize, u32_at(e, 12) as usize);
        group.extend(&e[..12]);
        group.extend((i as u16 + 1).to_le_bytes());
        data.push(&ico[at..at + len]);
    }
    let (about, manifest) = (version(), manifest(arch));
    data.extend([&group[..], &about, manifest.as_bytes()]);

    // the tree of a resource section: type (icon, group, version, manifest), then id, then language
    let kinds = [(3, n), (14, 1), (16, 1), (24, 1)];
    let dir = |count: usize| 16 + 8 * count;
    let ids: usize = kinds.iter().map(|k| dir(k.1)).sum();
    let leaves = |i: usize| dir(kinds.len()) + ids + i * dir(1);
    let entries = leaves(data.len());
    let blobs = entries + 16 * data.len();
    let mut rsrc = Vec::new();
    let head = |v: &mut Vec<u8>, count: usize| {
        v.extend([0; 14]);
        v.extend((count as u16).to_le_bytes());
    };
    let row = |v: &mut Vec<u8>, id: usize, to: usize, sub: bool| {
        v.extend((id as u32).to_le_bytes());
        v.extend((to as u32 | if sub { 1 << 31 } else { 0 }).to_le_bytes());
    };
    head(&mut rsrc, kinds.len());
    let mut to = dir(kinds.len());
    for (kind, count) in kinds {
        row(&mut rsrc, kind, to, true);
        to += dir(count);
    }
    let mut leaf = 0;
    for (_, count) in kinds {
        head(&mut rsrc, count);
        for id in 1..=count {
            row(&mut rsrc, id, leaves(leaf), true);
            leaf += 1;
        }
    }
    for i in 0..data.len() {
        head(&mut rsrc, 1);
        row(&mut rsrc, 1033, entries + 16 * i, false);
    }
    assert_eq!(rsrc.len(), entries);
    let mut at = blobs;
    for d in &data {
        for x in [at, d.len(), 0, 0] {
            rsrc.extend((x as u32).to_le_bytes());
        }
        at += (d.len() + 7) & !7;
    }
    for d in &data {
        rsrc.extend(*d);
        rsrc.resize((rsrc.len() + 7) & !7, 0);
    }

    // one section, a relocation per data entry (its address counts from the start of the image), one symbol
    let (machine, rva): (u16, u16) = match arch {
        "x86" => (0x14c, 7),
        "aarch64" => (0xaa64, 2),
        _ => (0x8664, 3),
    };
    let raw = 20 + 40;
    let relocs = raw + rsrc.len();
    let symbols = relocs + 10 * data.len();
    let mut o = Vec::new();
    o.extend(machine.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    for x in [0, symbols as u32, 1] {
        o.extend(x.to_le_bytes());
    }
    o.extend([0; 4]);
    o.extend(b".rsrc\0\0\0");
    for x in [0, 0, rsrc.len() as u32, raw as u32, relocs as u32, 0] {
        o.extend(x.to_le_bytes());
    }
    o.extend((data.len() as u16).to_le_bytes());
    o.extend([0; 2]);
    o.extend(0x4000_0040u32.to_le_bytes());
    o.extend(&rsrc);
    for i in 0..data.len() {
        o.extend(((entries + 16 * i) as u32).to_le_bytes());
        o.extend(0u32.to_le_bytes());
        o.extend(rva.to_le_bytes());
    }
    o.extend(b".rsrc\0\0\0");
    o.extend(0u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend([0, 0, 3, 0]);
    o.extend(4u32.to_le_bytes());
    o
}
