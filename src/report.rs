//! Text and JSON rendering for resolved chains and resolver failures.

use crate::resolve::{Chain, ResolveError};

/// Human readable rendering of a resolved chain.
pub fn chain_text(chain: &Chain) -> String {
    let mut out = String::new();
    out.push_str(&format!("start:     {}\n", chain.start.display()));
    for (index, hop) in chain.hops.iter().enumerate() {
        out.push_str(&format!(
            "hop {:<5} {} -> {}\n",
            index + 1,
            hop.link.display(),
            hop.target.display()
        ));
    }
    out.push_str(&format!("resolved:  {}\n", chain.resolved.display()));
    out.push_str(&format!("depth:     {}\n", chain.depth()));
    out
}

/// Single line JSON rendering of a resolved chain.
pub fn chain_json(chain: &Chain) -> String {
    let hops: Vec<String> = chain
        .hops
        .iter()
        .map(|hop| {
            format!(
                "{{\"link\":\"{}\",\"target\":\"{}\"}}",
                escape(&hop.link.display().to_string()),
                escape(&hop.target.display().to_string())
            )
        })
        .collect();
    format!(
        "{{\"start\":\"{}\",\"resolved\":\"{}\",\"depth\":{},\"hops\":[{}]}}",
        escape(&chain.start.display().to_string()),
        escape(&chain.resolved.display().to_string()),
        chain.depth(),
        hops.join(",")
    )
}

/// Human readable rendering of a resolver failure.
pub fn error_text(err: &ResolveError) -> String {
    match err {
        ResolveError::Missing(path) => format!("schain: {}: no such file", path.display()),
        ResolveError::Cycle { hops, index } => {
            let at = hops
                .get(*index)
                .map(|hop| hop.link.display().to_string())
                .unwrap_or_else(|| "unknown".to_string());
            format!("schain: cycle after {} hops at {}", hops.len(), at)
        }
        ResolveError::TooDeep { hops, limit } => {
            format!("schain: hop budget {limit} exhausted after {} hops", hops.len())
        }
        ResolveError::Io { path, kind } => format!("schain: {}: {kind:?}", path.display()),
    }
}

/// Single line JSON rendering of a resolver failure.
pub fn error_json(err: &ResolveError) -> String {
    let (code, detail) = match err {
        ResolveError::Missing(path) => ("missing", path.display().to_string()),
        ResolveError::Cycle { hops, index } => ("cycle", format!("{} {}", hops.len(), index)),
        ResolveError::TooDeep { hops, limit } => ("too_deep", format!("{} {}", hops.len(), limit)),
        ResolveError::Io { path, kind } => ("io", format!("{} {kind:?}", path.display())),
    };
    format!("{{\"error\":\"{code}\",\"detail\":\"{}\"}}", escape(&detail))
}

fn escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}
