//! Repository invariants that used to live as prose in CLAUDE.md / skills.
//!
//! Each test here replaces a written rule with a mechanical check. If one
//! fails, the message says what rule was broken and how to fix it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn files_under(dir: &str, exts: &[&str]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![Path::new(ROOT).join(dir)];
    while let Some(d) = stack.pop() {
        let Ok(entries) = fs::read_dir(&d) else {
            continue;
        };
        for e in entries.flatten() {
            let p = e.path();
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if p.is_dir() {
                if !matches!(name, "node_modules" | ".next" | "target") {
                    stack.push(p);
                }
            } else if exts.iter().any(|x| name.ends_with(x)) {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

fn rel(p: &Path) -> String {
    p.strip_prefix(ROOT)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/")
}

/// Strip `//` line comments (good enough: we only scan for identifiers).
fn code_lines(src: &str) -> impl Iterator<Item = (usize, &str)> {
    src.lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.split("//").next().unwrap_or("")))
}

fn has_word(line: &str, word: &str) -> bool {
    line.match_indices(word).any(|(i, _)| {
        let before = line[..i].chars().last();
        let after = line[i + word.len()..].chars().next();
        let is_ident = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        !is_ident(before) && !is_ident(after)
    })
}

/// Everything executed inside a block must be bit-identical on every
/// validator, so floats are banned in the modules that touch state.
#[test]
fn no_floats_in_deterministic_modules() {
    let mut hits = Vec::new();
    for dir in [
        "src/app",
        "src/consensus",
        "src/types",
        "src/storage",
        "src/crypto",
    ] {
        for f in files_under(dir, &[".rs"]) {
            let src = fs::read_to_string(&f).unwrap();
            for (n, line) in code_lines(&src) {
                if has_word(line, "f32") || has_word(line, "f64") || line.contains("as_secs_f") {
                    hits.push(format!("{}:{n}: {}", rel(&f), line.trim()));
                }
            }
        }
    }
    assert!(
        hits.is_empty(),
        "floats in deterministic modules (use i64 cents / i64 1e-8 size units, i128 \
         intermediates, Duration comparisons):\n{}",
        hits.join("\n")
    );
}

/// Domain modules return typed `thiserror` errors; `anyhow` is only for
/// binaries / IO boundaries (api, network, storage, consensus runner).
#[test]
fn domain_modules_use_typed_errors() {
    let mut hits = Vec::new();
    for dir in ["src/app", "src/types", "src/crypto"] {
        for f in files_under(dir, &[".rs"]) {
            let src = fs::read_to_string(&f).unwrap();
            for (n, line) in code_lines(&src) {
                if has_word(line, "anyhow") {
                    hits.push(format!("{}:{n}", rel(&f)));
                }
            }
        }
    }
    assert!(
        hits.is_empty(),
        "use a thiserror enum instead of anyhow in:\n{}",
        hits.join("\n")
    );
}

/// Files may not exceed 500 lines. Files already over the limit are listed in
/// tests/loc_baseline.txt with a ceiling; they may shrink but not grow.
#[test]
fn file_size_ratchet() {
    const LIMIT: usize = 500;
    let baseline_path = Path::new(ROOT).join("tests/loc_baseline.txt");
    let baseline: BTreeMap<String, usize> = fs::read_to_string(&baseline_path)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (n, p) = l.trim().split_once(char::is_whitespace).unwrap();
            (p.trim().to_string(), n.parse().unwrap())
        })
        .collect();

    let mut files = files_under("src", &[".rs"]);
    files.extend(files_under("tests", &[".rs"]));
    for d in ["web/app", "web/components", "web/lib"] {
        files.extend(files_under(d, &[".ts", ".tsx"]));
    }

    let mut errors = Vec::new();
    let mut seen = BTreeSet::new();
    for f in &files {
        let path = rel(f);
        let lines = fs::read_to_string(f).unwrap().lines().count();
        match baseline.get(&path) {
            Some(&ceiling) => {
                seen.insert(path.clone());
                if lines > ceiling {
                    errors.push(format!(
                        "{path}: {lines} lines > baseline {ceiling}; split it"
                    ));
                } else if lines <= LIMIT {
                    errors.push(format!(
                        "{path}: now {lines} lines; delete its baseline entry"
                    ));
                } else if lines < ceiling {
                    errors.push(format!(
                        "{path}: shrank to {lines}; lower its baseline to {lines}"
                    ));
                }
            }
            None if lines > LIMIT => errors.push(format!(
                "{path}: {lines} lines > {LIMIT}; split into modules"
            )),
            None => {}
        }
    }
    for stale in baseline.keys().filter(|k| !seen.contains(*k)) {
        errors.push(format!(
            "{stale}: in baseline but missing; delete its entry"
        ));
    }
    assert!(
        errors.is_empty(),
        "file size ratchet:\n{}",
        errors.join("\n")
    );
}

/// Every env var the binaries read must be documented in .env.example.
#[test]
fn env_vars_documented() {
    let example = fs::read_to_string(Path::new(ROOT).join(".env.example")).unwrap();
    let mut missing = BTreeSet::new();
    for f in files_under("src", &[".rs"]) {
        let src = fs::read_to_string(&f).unwrap();
        for (i, _) in src.match_indices("env::var(\"") {
            let rest = &src[i + "env::var(\"".len()..];
            let name = &rest[..rest.find('"').unwrap()];
            if !example.contains(name) {
                missing.insert(format!("{name} ({})", rel(&f)));
            }
        }
    }
    assert!(missing.is_empty(), "add to .env.example: {missing:?}");
}

/// Parse `Name(type a,type b)` EIP-712 encodings from Rust byte literals.
fn rust_eip712_types() -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for f in ["src/crypto/eip712.rs", "src/crypto/agent.rs"] {
        let src = fs::read_to_string(Path::new(ROOT).join(f)).unwrap();
        for (i, _) in src.match_indices("b\"") {
            let lit = &src[i + 2..];
            let lit = &lit[..lit.find('"').unwrap()];
            if let Some((name, _)) = lit.split_once('(') {
                if lit.ends_with(')') && name.chars().all(char::is_alphanumeric) {
                    out.insert(name.to_string(), lit.to_string());
                }
            }
        }
    }
    out
}

/// First '...' or "..." string literal in `s`.
fn first_quoted(s: &str) -> Option<String> {
    let start = s.find(['\'', '"'])?;
    let quote = s[start..].chars().next()?;
    let rest = &s[start + 1..];
    Some(rest[..rest.find(quote)?].to_string())
}

/// Parse `Name: [ { name: 'x', type: 'y' }, ... ]` blocks from the frontend.
fn ts_eip712_types() -> BTreeMap<String, String> {
    let src = fs::read_to_string(Path::new(ROOT).join("web/lib/wallet/types.ts")).unwrap();
    let mut out = BTreeMap::new();
    let mut lines = src.lines().peekable();
    while let Some(line) = lines.next() {
        let t = line.trim();
        let Some(name) = t.strip_suffix(": [") else {
            continue;
        };
        if !name.chars().all(char::is_alphanumeric) || name == "EIP712Domain" {
            continue;
        }
        let mut fields = Vec::new();
        for l in lines.by_ref() {
            let l = l.trim();
            if l.starts_with(']') {
                break;
            }
            let get = |key: &str| first_quoted(&l[l.find(key)? + key.len()..]);
            if let (Some(n), Some(ty)) = (get("name:"), get("type:")) {
                fields.push(format!("{ty} {n}"));
            }
        }
        out.insert(name.to_string(), format!("{name}({})", fields.join(",")));
    }
    out
}

/// The frontend signs with web/lib/wallet/types.ts; the backend verifies with
/// src/crypto. Any drift silently breaks every signature.
#[test]
fn eip712_types_match_frontend() {
    let rust = rust_eip712_types();
    let ts = ts_eip712_types();
    assert!(ts.len() >= 4, "parsed too few TS EIP-712 types: {ts:?}");
    for (name, enc) in &ts {
        assert_eq!(
            rust.get(name),
            Some(enc),
            "EIP-712 type `{name}` differs between web/lib/wallet/types.ts and src/crypto"
        );
    }
}

#[test]
fn eip712_domain_matches_frontend() {
    let d = hyperlicked::crypto::EIP712Domain::default();
    let cfg = fs::read_to_string(Path::new(ROOT).join("web/lib/config.ts")).unwrap();
    let block = &cfg[cfg
        .find("eip712:")
        .expect("eip712 block in web/lib/config.ts")..];
    let default_of = |key: &str| -> String {
        let rest = &block[block.find(key).unwrap()..];
        first_quoted(&rest[rest.find("||").unwrap() + 2..]).unwrap()
    };
    assert_eq!(default_of("name:"), d.name);
    assert_eq!(default_of("version:"), d.version);
    assert_eq!(default_of("chainId:"), d.chain_id.to_string());
    assert_eq!(
        default_of("verifyingContract:").to_lowercase(),
        d.verifying_contract.to_string().to_lowercase()
    );
}

/// Frontend structure rules that biome can't express.
#[test]
fn frontend_boundaries() {
    let mut errors = Vec::new();
    for d in ["web/app", "web/components", "web/lib"] {
        for f in files_under(d, &[".ts", ".tsx"]) {
            let path = rel(&f);
            let src = fs::read_to_string(&f).unwrap();
            if path != "web/lib/api.ts" && src.contains("fetch(") {
                errors.push(format!("{path}: REST calls go through web/lib/api.ts"));
            }
            if src.contains("useTradingStore()") || src.contains("useWalletStore()") {
                errors.push(format!(
                    "{path}: subscribe with a selector (useShallow), not the whole store"
                ));
            }
            if path.starts_with("web/components") || path.starts_with("web/app") {
                let uses_hooks = [
                    "useState",
                    "useEffect",
                    "useCallback",
                    "useMemo",
                    "useRef",
                    "Store(",
                ]
                .iter()
                .any(|h| src.contains(h));
                if uses_hooks && !src.contains("use client") {
                    errors.push(format!("{path}: uses hooks but lacks 'use client'"));
                }
            }
        }
    }
    assert!(
        errors.is_empty(),
        "frontend boundaries:\n{}",
        errors.join("\n")
    );
}
