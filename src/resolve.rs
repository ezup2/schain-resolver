//! Hop-by-hop symbolic link resolution.
//!
//! Every visited path is stored in a `HashMap` that maps the path to its index
//! in the chain. The map serves two purposes: it detects loops and it reports
//! the exact hop where a loop closes.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

/// Hop budget used when the caller does not pass `--max-depth`.
pub const DEFAULT_MAX_DEPTH: usize = 40;

/// A single link followed during resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hop {
    pub link: PathBuf,
    pub target: PathBuf,
}

/// A chain that ended at a path which is not a symbolic link.
#[derive(Debug, Clone)]
pub struct Chain {
    pub start: PathBuf,
    pub hops: Vec<Hop>,
    pub resolved: PathBuf,
}

impl Chain {
    /// Number of links that were followed.
    pub fn depth(&self) -> usize {
        self.hops.len()
    }
}

/// Failure modes of [`resolve_chain`].
#[derive(Debug)]
pub enum ResolveError {
    Missing(PathBuf),
    Cycle { hops: Vec<Hop>, index: usize },
    TooDeep { hops: Vec<Hop>, limit: usize },
    Io { path: PathBuf, kind: io::ErrorKind },
}

impl ResolveError {
    /// Process exit code associated with the failure.
    pub fn exit_code(&self) -> i32 {
        match self {
            ResolveError::Missing(_) => 1,
            ResolveError::Cycle { .. } => 2,
            ResolveError::TooDeep { .. } => 3,
            ResolveError::Io { .. } => 4,
        }
    }
}

/// Resolve `start` until a non-link path or a failure is reached.
pub fn resolve_chain(start: &Path, max_depth: usize) -> Result<Chain, ResolveError> {
    let start = normalize(&absolute(start));
    let mut hops: Vec<Hop> = Vec::new();
    let mut seen: HashMap<PathBuf, usize> = HashMap::new();
    let mut current = start.clone();

    loop {
        if let Some(&index) = seen.get(&current) {
            return Err(ResolveError::Cycle { hops, index });
        }
        seen.insert(current.clone(), hops.len());

        let meta = fs::symlink_metadata(&current).map_err(|err| match err.kind() {
            io::ErrorKind::NotFound => ResolveError::Missing(current.clone()),
            kind => ResolveError::Io { path: current.clone(), kind },
        })?;

        if !meta.file_type().is_symlink() {
            return Ok(Chain { start, hops, resolved: current });
        }
        if hops.len() >= max_depth {
            return Err(ResolveError::TooDeep { hops, limit: max_depth });
        }

        let raw = fs::read_link(&current).map_err(|err| ResolveError::Io {
            path: current.clone(),
            kind: err.kind(),
        })?;
        let target = normalize(&join_target(&current, &raw));
        hops.push(Hop { link: current, target: target.clone() });
        current = target;
    }
}

fn absolute(path: &Path) -> PathBuf {
    if path.is_absolute() {
        return path.to_path_buf();
    }
    match std::env::current_dir() {
        Ok(cwd) => cwd.join(path),
        Err(_) => path.to_path_buf(),
    }
}

fn join_target(link: &Path, target: &Path) -> PathBuf {
    if target.is_absolute() {
        return target.to_path_buf();
    }
    match link.parent() {
        Some(parent) => parent.join(target),
        None => target.to_path_buf(),
    }
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}
