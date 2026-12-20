//! With `--features debug-checks`: a double free and a write past a block's end abort with a message.
//! Each misuse runs in a child process (this same test binary, selected by an environment variable).
#![cfg(feature = "debug-checks")]
use std::alloc::{GlobalAlloc, Layout};
use std::process::Command;

#[global_allocator]
static GLOBAL: zalloc::ZAlloc = zalloc::ZAlloc;

fn misuse(kind: &str) {
    let l = Layout::from_size_align(40, 8).unwrap();
    unsafe {
        let p = GLOBAL.alloc(l);
        match kind {
            "double_free" => {
                GLOBAL.dealloc(p, l);
                GLOBAL.dealloc(p, l);
            }
            "overflow" => {
                // 41 bytes live in a 48-byte block, so the 7 bytes after them are canaries.
                let l = Layout::from_size_align(41, 8).unwrap();
                let p = GLOBAL.alloc(l);
                *p.add(41) = 1;
                GLOBAL.dealloc(p, l);
            }
            "foreign" => {
                let q = p.add(8);
                GLOBAL.dealloc(q, l);
            }
            _ => {}
        }
    }
}

fn run_child(kind: &str) -> String {
    let exe = std::env::current_exe().unwrap();
    let out = Command::new(exe).arg("--exact").arg("child").arg("--nocapture").env("ZALLOC_MISUSE", kind).output().unwrap();
    assert!(!out.status.success(), "{kind}: child should abort");
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn child() {
    if let Ok(kind) = std::env::var("ZALLOC_MISUSE") {
        misuse(&kind);
    }
}

#[test]
fn double_free_is_detected() {
    assert!(run_child("double_free").contains("zalloc: double free"));
}

#[test]
fn overflow_is_detected() {
    assert!(run_child("overflow").contains("zalloc: canary overwritten"));
}

#[test]
fn foreign_pointer_is_detected() {
    assert!(run_child("foreign").contains("zalloc: free of a pointer that is not a block start"));
}

#[test]
fn normal_use_passes_checks() {
    for seed in 0..3 {
        unsafe { zalloc::check::stress(&GLOBAL, seed, 20_000, 300, true) };
    }
    let v: Vec<String> = (0..10_000).map(|i| i.to_string()).collect();
    assert_eq!(v.len(), 10_000);
}
