//! Puts icon/spider.ico into the exe as a resource. No windres and no crates: the COFF object with the .rsrc section is written here.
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
    data.push(&group);

    // the tree of a resource section: type, then id, then language
    let dir = |count: usize| 16 + 8 * count;
    let types = dir(2);
    let icons = types + dir(n);
    let groups = icons + dir(1);
    let leaves = |i: usize| groups + i * dir(1);
    let entries = leaves(n + 1);
    let blobs = entries + 16 * (n + 1);
    let mut rsrc = Vec::new();
    let head = |v: &mut Vec<u8>, count: usize| {
        v.extend([0; 14]);
        v.extend((count as u16).to_le_bytes());
    };
    let row = |v: &mut Vec<u8>, id: usize, to: usize, sub: bool| {
        v.extend((id as u32).to_le_bytes());
        v.extend((to as u32 | if sub { 1 << 31 } else { 0 }).to_le_bytes());
    };
    head(&mut rsrc, 2);
    row(&mut rsrc, 3, types, true);
    row(&mut rsrc, 14, icons, true);
    head(&mut rsrc, n);
    for i in 0..n {
        row(&mut rsrc, i + 1, leaves(i), true);
    }
    head(&mut rsrc, 1);
    row(&mut rsrc, 1, leaves(n), true);
    for i in 0..=n {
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
