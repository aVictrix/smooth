//! Packs the languages. The `@` lines of each file stay as they are, because all of them are read to find the language of
//! Windows. The rest is squeezed, with the English texts apart: they are the same in every file.
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::{env, fs};

/// What the program is called in the texts, and what this copy of it is called on screen (`NAME` in `lib.rs`).
const APP: &str = "Smooth";
const NAME: &str = "A";

fn squeeze(lines: &[&str]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec(lines.join("\n").as_bytes(), 10)
}

fn texts(file: &str) -> impl Iterator<Item = (&str, &str)> {
    file.lines().filter(|l| !l.starts_with('@')).filter_map(|l| l.split_once(" = "))
}

fn main() {
    println!("cargo:rerun-if-changed=src/lang");
    let out = env::var("OUT_DIR").expect("cargo says where to");
    let write = |name: String, what: &[u8]| fs::write(Path::new(&out).join(name), what).expect("the packed languages can be written");
    let mut files: Vec<_> = fs::read_dir("src/lang").expect("src/lang").flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x == "txt")).collect();
    files.sort();
    let files: Vec<_> = files.iter().map(|p| (p.file_stem().unwrap_or_default().to_string_lossy(), fs::read_to_string(p).expect("a language is UTF-8"))).collect();

    let mut keys = vec![];
    let mut seen = HashSet::new();
    for (_, all) in &files {
        keys.extend(texts(all).map(|(key, _)| key).filter(|k| seen.insert(*k)));
    }
    write("keys".into(), &squeeze(&keys));
    for (code, all) in &files {
        let head: Vec<_> = all.lines().take_while(|l| l.starts_with('@')).collect();
        write(format!("{code}.head"), head.join("\n").as_bytes());
        let own: HashMap<_, _> = texts(all).collect();
        // A text that is missing leaves its line empty. Those with the name of the program get the one this copy has.
        let named = |k: &str, t: &str| if k.contains(APP) { if t.is_empty() { k } else { t }.replace(APP, NAME) } else { t.to_owned() };
        let lines: Vec<_> = keys.iter().map(|k| named(k, own.get(k).map_or("", |v| v.trim()))).collect();
        let lines: Vec<_> = lines.iter().map(|l| l.as_str()).collect();
        write(format!("{code}.texts"), &squeeze(&lines));
    }
}
