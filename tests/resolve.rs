#![cfg(unix)]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use schain::resolve::{resolve_chain, ResolveError, DEFAULT_MAX_DEPTH};

struct Tree {
    root: PathBuf,
}

impl Tree {
    fn new(tag: &str) -> Tree {
        let root = std::env::temp_dir().join(format!("schain-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("create temp tree");
        Tree { root }
    }

    fn file(&self, name: &str) -> PathBuf {
        let path = self.root.join(name);
        fs::write(&path, b"target\n").expect("write file");
        path
    }

    fn link(&self, name: &str, target: &Path) -> PathBuf {
        let path = self.root.join(name);
        symlink(target, &path).expect("create link");
        path
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn follows_two_hop_chain() {
    let tree = Tree::new("chain");
    let file = tree.file("real.txt");
    let middle = tree.link("middle", &file);
    let head = tree.link("head", &middle);

    let chain = resolve_chain(&head, DEFAULT_MAX_DEPTH).expect("resolves");
    assert_eq!(chain.depth(), 2);
    assert_eq!(chain.resolved, file);
}

#[test]
fn self_link_reports_cycle() {
    let tree = Tree::new("cycle");
    let path = tree.root.join("loop");
    symlink(&path, &path).expect("create loop");

    match resolve_chain(&path, DEFAULT_MAX_DEPTH) {
        Err(ResolveError::Cycle { index, .. }) => assert_eq!(index, 0),
        other => panic!("expected cycle, got {other:?}"),
    }
}

#[test]
fn depth_guard_trips() {
    let tree = Tree::new("depth");
    let file = tree.file("leaf.txt");
    let first = tree.link("a", &file);
    let second = tree.link("b", &first);

    match resolve_chain(&second, 1) {
        Err(ResolveError::TooDeep { limit, .. }) => assert_eq!(limit, 1),
        other => panic!("expected depth error, got {other:?}"),
    }
}

#[test]
fn dangling_target_is_reported() {
    let tree = Tree::new("dangling");
    let ghost = tree.root.join("ghost.txt");
    let link = tree.link("dangling", &ghost);

    match resolve_chain(&link, DEFAULT_MAX_DEPTH) {
        Err(ResolveError::Missing(path)) => assert_eq!(path, ghost),
        other => panic!("expected missing target, got {other:?}"),
    }
}

#[test]
fn missing_start_is_reported() {
    let tree = Tree::new("start");
    let absent = tree.root.join("absent.txt");

    match resolve_chain(&absent, DEFAULT_MAX_DEPTH) {
        Err(ResolveError::Missing(path)) => assert_eq!(path, absent),
        other => panic!("expected missing start, got {other:?}"),
    }
}
