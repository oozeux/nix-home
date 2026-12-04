use std::{
    env, fs,
    path::{Component, Path, PathBuf},
    process::Command,
};

// ───────────────────────── Salida JSON (sin dependencias) ─────────────────────────

enum J {
    Null,
    Bool(bool),
    Num(usize),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(&'static str, J)>),
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

impl J {
    fn render(&self) -> String {
        match self {
            J::Null => "null".into(),
            J::Bool(b) => b.to_string(),
            J::Num(n) => n.to_string(),
            J::Str(s) => esc(s),
            J::Arr(a) => format!("[{}]", a.iter().map(J::render).collect::<Vec<_>>().join(",")),
            J::Obj(o) => format!(
                "{{{}}}",
                o.iter().map(|(k, v)| format!("{}:{}", esc(k), v.render())).collect::<Vec<_>>().join(",")
            ),
        }
    }
}

fn s(x: impl Into<String>) -> J {
    J::Str(x.into())
}

fn emit(ok: bool, data: J, error: Option<String>) {
    let err = error.map(J::Str).unwrap_or(J::Null);
    println!("{}", J::Obj(vec![("ok", J::Bool(ok)), ("data", data), ("error", err)]).render());
}

fn fail(msg: impl Into<String>) {
    emit(false, J::Null, Some(msg.into()));
}

// ───────────────────────── Repositorio ─────────────────────────

fn find_repo(start: &Path) -> Option<PathBuf> {
    let mut current = start.canonicalize().ok()?;
    loop {
        if current.join("flake.nix").exists() && current.join("configuration.nix").exists() {
            return Some(current);
        }
        if !current.pop() {
            return None;
        }
    }
}

fn resolve_repo(arg: Option<&String>) -> Result<PathBuf, String> {
    let start = arg
        .filter(|a| !a.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var("NIXHOME_REPO").ok().map(PathBuf::from))
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    find_repo(&start).ok_or_else(|| {
        "No encontré flake.nix y configuration.nix en esa ruta ni en sus directorios superiores.".into()
    })
}

fn safe_rel(repo: &Path, rel: &str) -> Result<PathBuf, String> {
    let p = Path::new(rel);
    if p.is_absolute() || p.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("Ruta fuera del repositorio.".into());
    }
    if p.extension().and_then(|e| e.to_str()) != Some("nix") {
        return Err("Solo se pueden editar archivos .nix.".into());
    }
    let full = repo.join(p);
    if !full.is_file() {
        return Err(format!("No existe {rel}."));
    }
    Ok(full)
}

fn collect_nix_files(root: &Path, dir: &Path, out: &mut Vec<PathBuf>, skip_disabled: bool) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path.file_name().and_then(|x| x.to_str()).unwrap_or("");
        if name == ".git" || name == ".installer" || name.starts_with("result") || name == "target" {
            continue;
        }
        if skip_disabled && name.starts_with('_') {
            continue;
        }
        if path.is_dir() {
            collect_nix_files(root, &path, out, skip_disabled);
        } else if path.extension().and_then(|x| x.to_str()) == Some("nix") {
            out.push(path);
        }
    }
}

fn rel_of(repo: &Path, p: &Path) -> String {
    p.strip_prefix(repo).unwrap_or(p).display().to_string()
}

// ───────────────────────── Snapshots ─────────────────────────

fn snap_dir(repo: &Path) -> PathBuf {
    repo.join(".installer").join("snapshots")
}

fn snap_path(repo: &Path, rel: &str) -> PathBuf {
    snap_dir(repo).join(rel)
}

fn ensure_ignored(repo: &Path) {
    let gi = repo.join(".gitignore");
    let cur = fs::read_to_string(&gi).unwrap_or_default();
    if !cur.lines().any(|l| l.trim() == ".installer/" || l.trim() == ".installer") {
        let mut next = cur;
        if !next.is_empty() && !next.ends_with('\n') {
            next.push('\n');
        }
        next.push_str(".installer/\n");
        let _ = fs::write(gi, next);
    }
}

fn snapshot(repo: &Path, rel: &str) -> Result<(), String> {
    let src = safe_rel(repo, rel)?;
    let dst = snap_path(repo, rel);
    if dst.exists() {
        return Ok(());
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::copy(&src, &dst).map_err(|e| e.to_string())?;
    ensure_ignored(repo);
    Ok(())
}

fn write_atomic(path: &Path, contents: &str) -> Result<(), String> {
    let tmp = path.with_extension("nix.installer-tmp");
    fs::write(&tmp, contents).map_err(|e| e.to_string())?;
    if let Ok(meta) = fs::metadata(path) {
        let _ = fs::set_permissions(&tmp, meta.permissions());
    }
    fs::rename(&tmp, path).map_err(|e| e.to_string())
}

fn snapshot_files(repo: &Path) -> Vec<String> {
    let base = snap_dir(repo);
    let mut out = Vec::new();
    let mut all = Vec::new();
    collect_any(&base, &mut all);
    for p in all {
        if let Ok(rel) = p.strip_prefix(&base) {
            out.push(rel.display().to_string());
        }
    }
    out.sort();
    out
}

fn collect_any(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        if p.is_dir() {
            collect_any(&p, out);
        } else {
            out.push(p);
        }
    }
}

// ───────────────────────── Análisis de listas ─────────────────────────

#[derive(Debug, Clone)]
struct PkgList {
    kind: &'static str,
    open_line: usize,
    close_line: usize,
    with_pkgs: bool,
    single_line: bool,
    entries: Vec<(String, usize)>,
}

fn is_ident(s: &str) -> bool {
    let mut seg_start = true;
    if s.is_empty() {
        return false;
    }
    for ch in s.chars() {
        if seg_start {
            if !(ch.is_ascii_alphabetic() || ch == '_') {
                return false;
            }
            seg_start = false;
        } else if ch == '.' {
            seg_start = true;
        } else if !(ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' || ch == '\'') {
            return false;
        }
    }
    !seg_start
}

fn strip_comment(line: &str) -> String {
    let mut in_str = false;
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' {
            in_str = !in_str;
        }
        if !in_str && c == '#' {
            break;
        }
        out.push(c);
        i += 1;
    }
    out
}

fn depth_delta(s: &str) -> i32 {
    let mut d = 0;
    let mut in_str = false;
    for c in s.chars() {
        match c {
            '"' => in_str = !in_str,
            '[' | '(' | '{' if !in_str => d += 1,
            ']' | ')' | '}' if !in_str => d -= 1,
            _ => {}
        }
    }
    d
}

fn find_lists(text: &str) -> Vec<PkgList> {
    let lines: Vec<&str> = text.lines().collect();
    let mut lists = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let code = strip_comment(lines[i]);
        let mut t = code.trim();
        let kind = if let Some(p) = t.find("home.packages") {
            t = &t[p..];
            "home"
        } else if let Some(p) = t.find("environment.systemPackages") {
            t = &t[p..];
            "system"
        } else {
            i += 1;
            continue;
        };
        let Some(eq) = t.find('=') else {
            i += 1;
            continue;
        };
        let rhs = t[eq + 1..].trim();
        let with_pkgs = rhs.contains("with pkgs;");
        let Some(br) = rhs.find('[') else {
            i += 1;
            continue;
        };
        let after = &rhs[br + 1..];
        let single_line = {
            let mut d = 0;
            let mut closed = false;
            for c in rhs[br..].chars() {
                if c == '[' { d += 1 } else if c == ']' { d -= 1; if d == 0 { closed = true; break; } }
            }
            closed
        };
        if single_line {
            let inner = after.rsplit_once(']').map(|x| x.0).unwrap_or(after);
            let entries = inner
                .split_whitespace()
                .filter(|tok| is_ident(tok.trim_start_matches("pkgs.")))
                .map(|tok| (tok.trim_start_matches("pkgs.").to_string(), i))
                .collect();
            lists.push(PkgList { kind, open_line: i, close_line: i, with_pkgs, single_line, entries });
            i += 1;
            continue;
        }
        let mut depth = depth_delta(&rhs[br..]);
        let mut entries = Vec::new();
        for tok in after.split_whitespace() {
            if depth == 1 && is_ident(tok.trim_start_matches("pkgs.")) {
                entries.push((tok.trim_start_matches("pkgs.").to_string(), i));
            }
        }
        let mut j = i + 1;
        let mut close = None;
        while j < lines.len() {
            let c = strip_comment(lines[j]);
            let ct = c.trim();
            let start_depth = depth;
            depth += depth_delta(ct);
            if start_depth == 1 {
                let body = ct.trim_end_matches(';').trim_end_matches(']').trim();
                if !body.contains(|c| "(){}[]=\";".contains(c)) {
                    for tok in body.split_whitespace() {
                        let name = tok.trim_start_matches("pkgs.");
                        if is_ident(name) {
                            entries.push((name.to_string(), j));
                        }
                    }
                }
            }
            if depth <= 0 {
                close = Some(j);
                break;
            }
            j += 1;
        }
        if let Some(c) = close {
            lists.push(PkgList { kind, open_line: i, close_line: c, with_pkgs, single_line, entries });
            i = c + 1;
        } else {
            i += 1;
        }
    }
    lists
}

fn indent_of(line: &str) -> String {
    line.chars().take_while(|c| *c == ' ' || *c == '\t').collect()
}

fn add_package(text: &str, attr: &str) -> Result<String, String> {
    if !is_ident(attr) {
        return Err(format!("Atributo no válido: {attr}"));
    }
    let lists = find_lists(text);
    let Some(list) = lists.first() else {
        return Err("Este archivo no tiene una lista home.packages ni environment.systemPackages.".into());
    };
    if list.entries.iter().any(|(a, _)| a == attr) {
        return Err(format!("{attr} ya está en este archivo."));
    }
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let trailing_nl = text.ends_with('\n');
    let value = if list.with_pkgs { attr.to_string() } else { format!("pkgs.{attr}") };

    if list.single_line {
        let l = &lines[list.open_line];
        let Some(pos) = l.rfind(']') else { return Err("Lista malformada.".into()) };
        let head = l[..pos].trim_end().to_string();
        lines[list.open_line] = format!("{head} {value} {}", &l[pos..]);
    } else {
        let commented = format!("# {attr}");
        let reuse = (list.open_line + 1..list.close_line).find(|&k| {
            let t = lines[k].trim();
            t == commented || t == format!("#{attr}")
        });
        if let Some(k) = reuse {
            let ind = indent_of(&lines[k]);
            lines[k] = format!("{ind}{value}");
        } else {
            let ind = list
                .entries
                .iter()
                .filter(|(_, ln)| *ln > list.open_line)
                .map(|(_, ln)| indent_of(&lines[*ln]))
                .next_back()
                .unwrap_or_else(|| format!("{}  ", indent_of(&lines[list.open_line])));
            let close = &lines[list.close_line];
            let close_trim = close.trim_start();
            if close_trim.starts_with(']') {
                lines.insert(list.close_line, format!("{ind}{value}"));
            } else {
                let pos = close.find(']').unwrap_or(close.len());
                let (before, rest) = close.split_at(pos);
                let before = before.to_string();
                let rest = rest.to_string();
                lines[list.close_line] = before;
                lines.insert(list.close_line + 1, format!("{ind}{value}"));
                lines.insert(list.close_line + 2, format!("{}{}", indent_of(&lines[list.open_line]), rest));
            }
        }
    }
    let mut out = lines.join("\n");
    if trailing_nl {
        out.push('\n');
    }
    Ok(out)
}

fn remove_package(text: &str, attr: &str) -> Result<String, String> {
    let lists = find_lists(text);
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    let trailing_nl = text.ends_with('\n');
    for list in &lists {
        for (a, ln) in &list.entries {
            if a != attr {
                continue;
            }
            let ln = *ln;
            let line = lines[ln].clone();
            let code = strip_comment(&line);
            let mut tokens = code.split_whitespace().collect::<Vec<_>>();
            let only_this = tokens.len() == 1 && tokens[0].trim_start_matches("pkgs.") == attr;
            if only_this && ln != list.open_line {
                lines.remove(ln);
            } else {
                tokens.retain(|t| t.trim_start_matches("pkgs.") != attr);
                let ind = indent_of(&line);
                let comment = line.find('#').map(|p| format!(" {}", &line[p..])).unwrap_or_default();
                lines[ln] = format!("{ind}{}{comment}", tokens.join(" "));
            }
            let mut out = lines.join("\n");
            if trailing_nl {
                out.push('\n');
            }
            return Ok(out);
        }
    }
    Err(format!("{attr} no está en una lista de paquetes de este archivo."))
}

// ───────────────────────── Comandos ─────────────────────────

fn detect_host(repo: &Path) -> String {
    let flake = fs::read_to_string(repo.join("flake.nix")).unwrap_or_default();
    if let Some(p) = flake.find("nixosConfigurations.") {
        let rest = &flake[p + "nixosConfigurations.".len()..];
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        if !name.is_empty() {
            return name;
        }
    }
    "nixos".into()
}

fn detect_channel(repo: &Path) -> String {
    let flake = fs::read_to_string(repo.join("flake.nix")).unwrap_or_default();
    for line in flake.lines() {
        if let Some(p) = line.find("NixOS/nixpkgs/") {
            let rest = &line[p + "NixOS/nixpkgs/".len()..];
            let name: String = rest.chars().take_while(|c| *c != '"' && *c != '?' && !c.is_whitespace()).collect();
            if name == "nixos-unstable" || name == "nixpkgs-unstable" {
                return "unstable".into();
            }
            if let Some(v) = name.strip_prefix("nixos-") {
                return v.to_string();
            }
        }
    }
    String::new()
}

fn cmd_status(repo: &Path) {
    let git = repo.join(".git").exists();
    let pending = pending_changes(repo)
        .into_iter()
        .map(|p| {
            J::Obj(vec![
                ("attr", s(p.attr)),
                ("file", s(p.file)),
                ("action", s(p.action)),
                ("kind", s(p.kind)),
                ("id", s(p.id)),
            ])
        })
        .collect();
    emit(
        true,
        J::Obj(vec![
            ("repo", s(repo.display().to_string())),
            ("host", s(detect_host(repo))),
            ("channel", s(detect_channel(repo))),
            ("git", J::Bool(git)),
            ("changed", J::Arr(changed_files(repo).into_iter().map(J::Str).collect())),
            ("pending", J::Arr(pending)),
            ("fingerprint", s(fingerprint(repo))),
            ("bootPending", J::Bool(activation_pending())),
        ]),
        None,
    );
}

fn changed_files(repo: &Path) -> Vec<String> {
    snapshot_files(repo)
        .into_iter()
        .filter(|rel| {
            let a = fs::read(snap_path(repo, rel)).unwrap_or_default();
            let b = fs::read(repo.join(rel)).unwrap_or_default();
            a != b
        })
        .collect()
}

// ───────────────────────── Estado pendiente ─────────────────────────

fn package_names(text: &str) -> Vec<String> {
    find_lists(text).into_iter().flat_map(|l| l.entries.into_iter().map(|(a, _)| a)).collect()
}

struct Pend {
    attr: String,
    file: String,
    action: &'static str,
    kind: &'static str,
    id: String,
}

fn pend(attr: String, file: String, action: &'static str, kind: &'static str, id: String) -> Pend {
    Pend { attr, file, action, kind, id }
}

fn pending_changes(repo: &Path) -> Vec<Pend> {
    let mut out = Vec::new();
    for rel in changed_files(repo) {
        let old = package_names(&fs::read_to_string(snap_path(repo, &rel)).unwrap_or_default());
        let new = package_names(&fs::read_to_string(repo.join(&rel)).unwrap_or_default());
        for p in new.iter().filter(|p| !old.contains(p)) {
            out.push(pend(p.clone(), rel.clone(), "add", "package", String::new()));
        }
        for p in old.iter().filter(|p| !new.contains(p)) {
            out.push(pend(p.clone(), rel.clone(), "remove", "package", String::new()));
        }
    }
    for (m, now) in module_changes(repo) {
        out.push(pend(
            format!("Módulo {}", m.label),
            m.path.clone(),
            if now { "add" } else { "remove" },
            "module",
            m.id.clone(),
        ));
    }
    if let Some((before, now)) = gpu_change(repo) {
        out.push(pend(format!("GPU: {before} → {now}"), "configuration.nix".into(), "add", "gpu", before));
    }
    if let Some((before, now)) = release_change(repo) {
        out.push(pend(format!("NixOS: {before} → {now}"), "flake.nix".into(), "add", "release", before));
    }
    out
}

fn fingerprint(repo: &Path) -> String {
    let files = changed_files(repo);
    let extra: String = module_changes(repo)
        .iter()
        .map(|(m, now)| format!("{}={}", m.id, now))
        .collect::<Vec<_>>()
        .join(",");
    if files.is_empty() && extra.is_empty() {
        return String::new();
    }
    let mut h: u64 = 0xcbf29ce484222325;
    for b in extra.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    for rel in files {
        let body = fs::read(repo.join(&rel)).unwrap_or_default();
        for b in rel.as_bytes().iter().chain(&[0u8]).chain(body.iter()) {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
    }
    format!("{h:016x}")
}

fn activation_pending() -> bool {
    match (fs::canonicalize("/run/current-system"), fs::canonicalize("/nix/var/nix/profiles/system")) {
        (Ok(running), Ok(profile)) => running != profile,
        _ => false,
    }
}

fn cmd_targets(repo: &Path) {
    let mut files = Vec::new();
    collect_nix_files(repo, repo, &mut files, true);
    files.sort();
    let mut out = Vec::new();
    for f in files {
        let Ok(text) = fs::read_to_string(&f) else { continue };
        let lists = find_lists(&text);
        if lists.is_empty() {
            continue;
        }
        let first = &lists[0];
        let pkgs: Vec<J> = lists
            .iter()
            .flat_map(|l| l.entries.iter())
            .map(|(a, ln)| J::Obj(vec![("attr", s(a.clone())), ("line", J::Num(ln + 1))]))
            .collect();
        out.push(J::Obj(vec![
            ("file", s(rel_of(repo, &f))),
            ("kind", s(first.kind)),
            ("packages", J::Arr(pkgs)),
        ]));
    }
    emit(true, J::Arr(out), None);
}

fn cmd_files(repo: &Path) {
    let mut files = Vec::new();
    collect_nix_files(repo, repo, &mut files, false);
    let mut rels: Vec<String> = files.iter().map(|f| rel_of(repo, f)).collect();
    rels.sort();
    emit(true, J::Arr(rels.into_iter().map(J::Str).collect()), None);
}

fn cmd_edit(repo: &Path, rel: &str, attr: &str, adding: bool) {
    let full = match safe_rel(repo, rel) {
        Ok(p) => p,
        Err(e) => return fail(e),
    };
    let text = match fs::read_to_string(&full) {
        Ok(t) => t,
        Err(e) => return fail(e.to_string()),
    };
    let next = if adding { add_package(&text, attr) } else { remove_package(&text, attr) };
    let next = match next {
        Ok(n) => n,
        Err(e) => return fail(e),
    };
    if let Err(e) = snapshot(repo, rel) {
        return fail(e);
    }
    match write_atomic(&full, &next) {
        Ok(()) => emit(true, J::Obj(vec![("file", s(rel)), ("attr", s(attr))]), None),
        Err(e) => fail(e),
    }
}

fn cmd_snapshot(repo: &Path, rel: &str) {
    match snapshot(repo, rel) {
        Ok(()) => emit(true, J::Obj(vec![("file", s(rel))]), None),
        Err(e) => fail(e),
    }
}

fn cmd_diff(repo: &Path) {
    let mut out = String::new();
    for rel in changed_files(repo) {
        let o = Command::new("diff")
            .args(["-u", "--label", &format!("a/{rel}"), "--label", &format!("b/{rel}")])
            .arg(snap_path(repo, &rel))
            .arg(repo.join(&rel))
            .output();
        if let Ok(o) = o {
            out.push_str(&String::from_utf8_lossy(&o.stdout));
        }
    }
    emit(true, s(out), None);
}

fn cmd_revert(repo: &Path) {
    let mut restored = Vec::new();
    for (m, now) in module_changes(repo) {
        if module_set(repo, &m, !now).is_ok() {
            restored.push(m.path.clone());
        }
    }
    let _ = fs::remove_file(modules_snap_path(repo));
    for rel in snapshot_files(repo) {
        let src = snap_path(repo, &rel);
        let dst = repo.join(&rel);
        if let Ok(text) = fs::read_to_string(&src) {
            if write_atomic(&dst, &text).is_ok() {
                restored.push(rel);
            }
        }
    }
    let _ = fs::remove_dir_all(snap_dir(repo));
    emit(true, J::Arr(restored.into_iter().map(J::Str).collect()), None);
}

fn cmd_accept(repo: &Path) {
    let _ = fs::remove_dir_all(snap_dir(repo));
    let _ = fs::remove_file(modules_snap_path(repo));
    emit(true, J::Obj(vec![]), None);
}


// ───────────────────────── Módulos opcionales ─────────────────────────

#[derive(Debug, Clone)]
struct Module {
    group: String,
    id: String,
    path: String,
    default_on: bool,
    label: String,
    desc: String,
    input: String,
}

fn load_modules(repo: &Path) -> Vec<Module> {
    let text = fs::read_to_string(repo.join("scripts").join("modules.conf")).unwrap_or_default();
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter_map(|l| {
            let f: Vec<&str> = l.split('|').collect();
            if f.len() < 6 {
                return None;
            }
            Some(Module {
                group: f[0].into(),
                id: f[1].into(),
                path: f[2].into(),
                default_on: f[3] == "on",
                label: f[4].into(),
                desc: f[5].into(),
                input: f.get(6).map(|x| x.trim().to_string()).unwrap_or_default(),
            })
        })
        .collect()
}

fn off_path(path: &str) -> String {
    let p = Path::new(path);
    let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
    match p.parent().and_then(|d| d.to_str()) {
        Some(d) if !d.is_empty() => format!("{d}/_{name}"),
        _ => format!("_{name}"),
    }
}

fn module_state(repo: &Path, m: &Module) -> Option<bool> {
    if repo.join(&m.path).is_file() {
        Some(true)
    } else if repo.join(off_path(&m.path)).is_file() {
        Some(false)
    } else {
        None
    }
}

fn input_head(line: &str, name: &str) -> Option<bool> {
    let t = line.trim_start();
    let commented = t.starts_with('#');
    let body = t.trim_start_matches('#').trim_start();
    let rest = body.strip_prefix(name)?;
    if !(rest.starts_with(' ') || rest.starts_with('=')) {
        return None;
    }
    let rest = rest.trim_start().strip_prefix('=')?;
    if rest.trim_start().starts_with('{') {
        Some(!commented)
    } else {
        None
    }
}

fn flake_input_state(text: &str, name: &str) -> Option<bool> {
    text.lines().find_map(|l| input_head(l, name))
}

fn flake_input_toggle(text: &str, name: &str, on: bool) -> Option<String> {
    let trailing_nl = text.ends_with('\n');
    let mut out: Vec<String> = Vec::new();
    let mut inblk = false;
    let mut found = false;
    for line in text.lines() {
        if !inblk && input_head(line, name).is_some() {
            inblk = true;
            found = true;
        }
        if inblk {
            let ind: String = line.chars().take_while(|c| c.is_whitespace()).collect();
            let t = line.trim_start();
            let body = t.trim_start_matches('#').trim();
            let ends = body == "};" || body == "}";
            if !on && !t.is_empty() && !t.starts_with('#') {
                out.push(format!("{ind}# {t}"));
            } else if on && t.starts_with('#') {
                let rest = t[1..].strip_prefix(' ').unwrap_or(&t[1..]);
                out.push(format!("{ind}{rest}"));
            } else {
                out.push(line.to_string());
            }
            if ends {
                inblk = false;
            }
            continue;
        }
        out.push(line.to_string());
    }
    if !found {
        return None;
    }
    let mut joined = out.join("\n");
    if trailing_nl {
        joined.push('\n');
    }
    Some(joined)
}

fn git_run(repo: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(args)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn move_module(repo: &Path, from: &str, to: &str) -> Result<(), String> {
    let in_git = repo.join(".git").exists();
    if in_git && git_run(repo, &["mv", "-f", "--", from, to]) {
        return Ok(());
    }
    fs::rename(repo.join(from), repo.join(to)).map_err(|e| e.to_string())?;
    if in_git {
        git_run(repo, &["add", "-A", "--", to]);
        git_run(repo, &["add", "-A", "--", from]);
    }
    Ok(())
}

fn module_set(repo: &Path, m: &Module, on: bool) -> Result<(), String> {
    let on_rel = m.path.clone();
    let off_rel = off_path(&m.path);
    let on_exists = repo.join(&on_rel).is_file();
    let off_exists = repo.join(&off_rel).is_file();
    if on_exists && off_exists {
        return Err(format!("Existen {on_rel} y {off_rel} a la vez; borra uno a mano."));
    }
    if !on_exists && !off_exists {
        return Err(format!("No existe {on_rel} ni {off_rel}."));
    }
    if !m.input.is_empty() {
        let flake = fs::read_to_string(repo.join("flake.nix")).map_err(|e| e.to_string())?;
        match flake_input_state(&flake, &m.input) {
            None => return Err(format!("No encontré el input '{}' en flake.nix.", m.input)),
            Some(cur) if cur != on => {
                let next = flake_input_toggle(&flake, &m.input, on).ok_or("No pude editar flake.nix.")?;
                snapshot(repo, "flake.nix")?;
                write_atomic(&repo.join("flake.nix"), &next)?;
            }
            Some(_) => {}
        }
    }
    if on && off_exists {
        move_module(repo, &off_rel, &on_rel)?;
    } else if !on && on_exists {
        move_module(repo, &on_rel, &off_rel)?;
    }
    Ok(())
}

fn modules_snap_path(repo: &Path) -> PathBuf {
    repo.join(".installer").join("modules.snap")
}

fn modules_snapshot(repo: &Path, mods: &[Module]) -> Result<(), String> {
    let path = modules_snap_path(repo);
    if path.exists() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body: String = mods
        .iter()
        .filter_map(|m| module_state(repo, m).map(|st| format!("{}={}\n", m.id, if st { "on" } else { "off" })))
        .collect();
    fs::write(path, body).map_err(|e| e.to_string())?;
    ensure_ignored(repo);
    Ok(())
}

fn module_changes(repo: &Path) -> Vec<(Module, bool)> {
    let Ok(snap) = fs::read_to_string(modules_snap_path(repo)) else { return Vec::new() };
    let mut out = Vec::new();
    for m in load_modules(repo) {
        let before = snap.lines().find_map(|l| l.strip_prefix(&format!("{}=", m.id)));
        let now = module_state(repo, &m);
        if let (Some(b), Some(n)) = (before, now) {
            if (b == "on") != n {
                out.push((m, n));
            }
        }
    }
    out
}

fn cmd_modules(repo: &Path) {
    let flake = fs::read_to_string(repo.join("flake.nix")).unwrap_or_default();
    let changed: Vec<String> = module_changes(repo).into_iter().map(|(m, _)| m.id).collect();
    let mut out = Vec::new();
    for m in load_modules(repo) {
        let Some(on) = module_state(repo, &m) else { continue };
        let input_ok = m.input.is_empty() || flake_input_state(&flake, &m.input).is_some();
        out.push(J::Obj(vec![
            ("id", s(m.id.clone())),
            ("group", s(m.group.clone())),
            ("label", s(m.label.clone())),
            ("desc", s(m.desc.clone())),
            ("path", s(m.path.clone())),
            ("on", J::Bool(on)),
            ("default", J::Bool(m.default_on)),
            ("input", s(m.input.clone())),
            ("available", J::Bool(input_ok)),
            ("changed", J::Bool(changed.contains(&m.id))),
        ]));
    }
    emit(true, J::Arr(out), None);
}

fn cmd_module_set(repo: &Path, id: &str, want: &str) {
    let on = match want {
        "on" => true,
        "off" => false,
        _ => return fail("Uso: module-set <repo> <id> on|off"),
    };
    let mods = load_modules(repo);
    let Some(m) = mods.iter().find(|m| m.id == id) else {
        return fail(format!("Módulo desconocido: {id}"));
    };
    if module_state(repo, m) == Some(on) {
        return emit(true, J::Obj(vec![("id", s(id)), ("on", J::Bool(on))]), None);
    }
    if let Err(e) = modules_snapshot(repo, &mods) {
        return fail(e);
    }
    match module_set(repo, m, on) {
        Ok(()) => emit(true, J::Obj(vec![("id", s(id)), ("on", J::Bool(on))]), None),
        Err(e) => fail(e),
    }
}

// ───────────────────────── GPU ─────────────────────────

const GPU_NV: &str = "./modules/hardware/gpu/nvidia.nix";
const GPU_AMD: &str = "./modules/hardware/gpu/amdgpu.nix";
const OBS_FILE: &str = "modules/apps/media/obs.nix";

fn gpu_line_on(text: &str, module: &str) -> bool {
    text.lines().any(|l| l.trim_start().starts_with(module))
}

fn gpu_of(text: &str) -> &'static str {
    match (gpu_line_on(text, GPU_NV), gpu_line_on(text, GPU_AMD)) {
        (true, true) => "both",
        (true, false) => "nvidia",
        (false, true) => "amd",
        _ => "none",
    }
}

fn gpu_toggle_lines(text: &str, module: &str, on: bool) -> String {
    let trailing_nl = text.ends_with('\n');
    let lines: Vec<String> = text
        .lines()
        .map(|l| {
            let t = l.trim_start();
            let ind: String = l.chars().take_while(|c| c.is_whitespace()).collect();
            let body = t.trim_start_matches('#').trim_start();
            if body.starts_with(module) {
                if on {
                    format!("{ind}{body}")
                } else {
                    format!("{ind}#{body}")
                }
            } else {
                l.to_string()
            }
        })
        .collect();
    let mut o = lines.join("\n");
    if trailing_nl {
        o.push('\n');
    }
    o
}

fn set_cuda(text: &str, on: bool) -> String {
    let (from, to) = if on { ("cudaSupport = false;", "cudaSupport = true;") } else { ("cudaSupport = true;", "cudaSupport = false;") };
    text.replace(from, to)
}

fn gpu_change(repo: &Path) -> Option<(String, String)> {
    let before = fs::read_to_string(snap_path(repo, "configuration.nix")).ok()?;
    let now = fs::read_to_string(repo.join("configuration.nix")).ok()?;
    let (b, n) = (gpu_of(&before), gpu_of(&now));
    if b != n {
        Some((b.to_string(), n.to_string()))
    } else {
        None
    }
}

fn cmd_gpu(repo: &Path) {
    let text = fs::read_to_string(repo.join("configuration.nix")).unwrap_or_default();
    emit(true, J::Obj(vec![("gpu", s(gpu_of(&text)))]), None);
}

fn cmd_gpu_set(repo: &Path, want: &str) {
    if !matches!(want, "nvidia" | "amd" | "none") {
        return fail("Uso: gpu-set <repo> nvidia|amd|none");
    }
    let text = match fs::read_to_string(repo.join("configuration.nix")) {
        Ok(t) => t,
        Err(e) => return fail(e.to_string()),
    };
    let next = gpu_toggle_lines(&gpu_toggle_lines(&text, GPU_NV, want == "nvidia"), GPU_AMD, want == "amd");
    if next == text {
        return emit(true, J::Obj(vec![("gpu", s(want))]), None);
    }
    if let Err(e) = snapshot(repo, "configuration.nix") {
        return fail(e);
    }
    if let Err(e) = write_atomic(&repo.join("configuration.nix"), &next) {
        return fail(e);
    }
    if repo.join(OBS_FILE).is_file() {
        if let Ok(obs) = fs::read_to_string(repo.join(OBS_FILE)) {
            let updated = set_cuda(&obs, want == "nvidia");
            if updated != obs && snapshot(repo, OBS_FILE).is_ok() {
                let _ = write_atomic(&repo.join(OBS_FILE), &updated);
            }
        }
    }
    emit(true, J::Obj(vec![("gpu", s(want))]), None)
}

// ───────────────────────── Versión de NixOS ─────────────────────────

const REL_PREFIX: &str = "NixOS/nixpkgs/nixos-";

fn valid_release(v: &str) -> bool {
    let b = v.as_bytes();
    b.len() == 5
        && b[0].is_ascii_digit()
        && b[1].is_ascii_digit()
        && b[2] == b'.'
        && (&v[3..] == "05" || &v[3..] == "11")
}

fn release_lines(text: &str) -> impl Iterator<Item = (usize, usize)> + '_ {
    text.lines().enumerate().filter_map(|(i, l)| {
        if l.trim_start().starts_with('#') {
            return None;
        }
        let p = l.find(REL_PREFIX)? + REL_PREFIX.len();
        let v = l.get(p..p + 5)?;
        valid_release(v).then_some((i, p))
    })
}

fn release_of(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    release_lines(text)
        .next()
        .map(|(i, p)| lines[i][p..p + 5].to_string())
        .unwrap_or_default()
}

fn release_input(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    release_lines(text)
        .next()
        .and_then(|(i, _)| lines[i].trim_start().split_once(".url").map(|(n, _)| n.trim().to_string()))
        .filter(|n| is_ident(n))
        .unwrap_or_else(|| "nixpkgs".into())
}

fn release_next(v: &str) -> String {
    let year: u32 = v.get(..2).and_then(|y| y.parse().ok()).unwrap_or(26);
    if v.ends_with("05") {
        format!("{year:02}.11")
    } else {
        format!("{:02}.05", year + 1)
    }
}

fn release_replace(text: &str, v: &str) -> String {
    let trailing_nl = text.ends_with('\n');
    let hits: Vec<(usize, usize)> = release_lines(text).collect();
    let lines: Vec<String> = text
        .lines()
        .enumerate()
        .map(|(i, l)| match hits.iter().find(|(n, _)| *n == i) {
            Some((_, p)) => format!("{}{}{}", &l[..*p], v, &l[*p + 5..]),
            None => l.to_string(),
        })
        .collect();
    let mut o = lines.join("\n");
    if trailing_nl {
        o.push('\n');
    }
    o
}

fn release_change(repo: &Path) -> Option<(String, String)> {
    let before = release_of(&fs::read_to_string(snap_path(repo, "flake.nix")).ok()?);
    let now = release_of(&fs::read_to_string(repo.join("flake.nix")).ok()?);
    (!before.is_empty() && before != now).then_some((before, now))
}

fn cmd_release(repo: &Path) {
    let text = fs::read_to_string(repo.join("flake.nix")).unwrap_or_default();
    let cur = release_of(&text);
    let next = if cur.is_empty() { String::new() } else { release_next(&cur) };
    emit(
        true,
        J::Obj(vec![
            ("release", s(cur)),
            ("next", s(next)),
            ("input", s(release_input(&text))),
        ]),
        None,
    );
}

fn cmd_release_set(repo: &Path, want: &str) {
    if !valid_release(want) {
        return fail("Versión no válida. Usa el formato AA.05 o AA.11 (por ejemplo 26.11).");
    }
    let text = match fs::read_to_string(repo.join("flake.nix")) {
        Ok(t) => t,
        Err(e) => return fail(e.to_string()),
    };
    if release_of(&text).is_empty() {
        return fail("No encontré el input de nixpkgs con formato NixOS/nixpkgs/nixos-AA.MM en flake.nix.");
    }
    let next = release_replace(&text, want);
    let input = release_input(&text);
    if next != text {
        if let Err(e) = snapshot(repo, "flake.nix") {
            return fail(e);
        }
        if let Err(e) = write_atomic(&repo.join("flake.nix"), &next) {
            return fail(e);
        }
    }
    emit(true, J::Obj(vec![("release", s(want)), ("input", s(input))]), None)
}

fn print_help() {
    eprintln!(
        "nix-home-installer — backend del instalador\n\n\
Uso:\n  nix-home-installer status [repo]\n  nix-home-installer targets [repo]\n  nix-home-installer files [repo]\n  nix-home-installer add <repo> <archivo.nix> <attr>\n  nix-home-installer remove <repo> <archivo.nix> <attr>\n  nix-home-installer snapshot <repo> <archivo.nix>\n  nix-home-installer modules [repo]\n  nix-home-installer module-set <repo> <id> on|off\n  nix-home-installer gpu [repo]\n  nix-home-installer gpu-set <repo> nvidia|amd|none\n  nix-home-installer release [repo]\n  nix-home-installer release-set <repo> AA.05|AA.11\n  nix-home-installer diff [repo]\n  nix-home-installer revert [repo]\n  nix-home-installer accept [repo]\n\nTodas las respuestas son JSON en una línea: {{ok, data, error}}."
    );
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("");
    if cmd.is_empty() || cmd == "help" || cmd == "--help" {
        return print_help();
    }
    let repo = match resolve_repo(args.get(1)) {
        Ok(r) => r,
        Err(e) => return fail(e),
    };
    match cmd {
        "status" => cmd_status(&repo),
        "targets" => cmd_targets(&repo),
        "files" => cmd_files(&repo),
        "diff" => cmd_diff(&repo),
        "modules" => cmd_modules(&repo),
        "module-set" => match (args.get(2), args.get(3)) {
            (Some(id), Some(v)) => cmd_module_set(&repo, id, v),
            _ => fail("Uso: module-set <repo> <id> on|off"),
        },
        "gpu" => cmd_gpu(&repo),
        "gpu-set" => match args.get(2) {
            Some(v) => cmd_gpu_set(&repo, v),
            None => fail("Uso: gpu-set <repo> nvidia|amd|none"),
        },
        "release" => cmd_release(&repo),
        "release-set" => match args.get(2) {
            Some(v) => cmd_release_set(&repo, v),
            None => fail("Uso: release-set <repo> AA.05|AA.11"),
        },
        "revert" => cmd_revert(&repo),
        "accept" => cmd_accept(&repo),
        "snapshot" => match args.get(2) {
            Some(f) => cmd_snapshot(&repo, f),
            None => fail("Falta el archivo."),
        },
        "add" | "remove" => match (args.get(2), args.get(3)) {
            (Some(f), Some(a)) => cmd_edit(&repo, f, a, cmd == "add"),
            _ => fail("Uso: add|remove <repo> <archivo.nix> <attr>"),
        },
        _ => print_help(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "{ pkgs, ... }:\n\n{\n  home.packages = with pkgs; [\n    # Browsers\n    brave \n    librewolf\n    # alacritty\n    (symlinkJoin { name = \"x\"; paths = [ a ]; })\n    foot # term\n  ];\n}\n";

    #[test]
    fn parses_entries() {
        let l = find_lists(SAMPLE);
        assert_eq!(l.len(), 1);
        let names: Vec<_> = l[0].entries.iter().map(|e| e.0.clone()).collect();
        assert_eq!(names, vec!["brave", "librewolf", "foot"]);
    }

    #[test]
    fn adds_and_uncomments() {
        let a = add_package(SAMPLE, "vivaldi").unwrap();
        assert!(a.contains("    foot # term\n    vivaldi\n  ];"));
        let b = add_package(SAMPLE, "alacritty").unwrap();
        assert!(b.contains("\n    alacritty\n"));
        assert!(add_package(SAMPLE, "brave").is_err());
    }

    #[test]
    fn removes() {
        let r = remove_package(SAMPLE, "librewolf").unwrap();
        assert!(!r.contains("librewolf"));
        let r = remove_package(SAMPLE, "foot").unwrap();
        assert!(r.contains("\n    # term\n") || !r.contains("foot"));
        assert!(remove_package(SAMPLE, "nope").is_err());
    }

    #[test]
    fn no_with_pkgs_prefixes() {
        let s = "{\n  environment.systemPackages = [\n    pkgs.git\n  ];\n}\n";
        let a = add_package(s, "htop").unwrap();
        assert!(a.contains("    pkgs.htop\n"));
    }

    #[test]
    fn single_line() {
        let s = "{ home.packages = with pkgs; [ git ]; }\n";
        let a = add_package(s, "htop").unwrap();
        assert!(a.contains("[ git htop ]"));
    }

    fn temp_repo(tag: &str) -> PathBuf {
        let d = env::temp_dir().join(format!("nh-test-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn pending_detects_add_and_remove() {
        let repo = temp_repo("pending");
        fs::write(repo.join("a.nix"), SAMPLE).unwrap();
        assert!(pending_changes(&repo).is_empty());
        assert_eq!(fingerprint(&repo), "");

        snapshot(&repo, "a.nix").unwrap();
        let next = remove_package(&add_package(SAMPLE, "vivaldi").unwrap(), "librewolf").unwrap();
        fs::write(repo.join("a.nix"), &next).unwrap();

        let p = pending_changes(&repo);
        assert!(p.iter().any(|x| x.attr == "vivaldi" && x.file == "a.nix" && x.action == "add"));
        assert!(p.iter().any(|x| x.attr == "librewolf" && x.file == "a.nix" && x.action == "remove"));
        assert_eq!(p.len(), 2);
        let _ = fs::remove_dir_all(&repo);
    }

    #[test]
    fn fingerprint_changes_with_content() {
        let repo = temp_repo("fp");
        fs::write(repo.join("a.nix"), SAMPLE).unwrap();
        snapshot(&repo, "a.nix").unwrap();
        fs::write(repo.join("a.nix"), add_package(SAMPLE, "vivaldi").unwrap()).unwrap();
        let one = fingerprint(&repo);
        fs::write(repo.join("a.nix"), add_package(SAMPLE, "htop").unwrap()).unwrap();
        let two = fingerprint(&repo);
        assert!(!one.is_empty() && one != two);
        let _ = fs::remove_dir_all(&repo);
    }

    const FLAKE: &str = "{\n  inputs = {\n    nixpkgs.url = \"x\";\n    #  mangowm = {\n    #    url = \"y\";\n    # };\n    umbriel = {\n      url = \"z\";\n    };\n  };\n}\n";

    #[test]
    fn flake_inputs_toggle() {
        assert_eq!(flake_input_state(FLAKE, "mangowm"), Some(false));
        assert_eq!(flake_input_state(FLAKE, "umbriel"), Some(true));
        assert_eq!(flake_input_state(FLAKE, "nope"), None);
        let on = flake_input_toggle(FLAKE, "mangowm", true).unwrap();
        assert_eq!(flake_input_state(&on, "mangowm"), Some(true));
        assert!(on.contains("url = \"y\";") && !on.contains("# url"));
        let off = flake_input_toggle(FLAKE, "umbriel", false).unwrap();
        assert_eq!(flake_input_state(&off, "umbriel"), Some(false));
        assert!(off.contains("# umbriel = {") && off.contains("# };"));
        assert!(off.contains("nixpkgs.url = \"x\";"));
        let back = flake_input_toggle(&off, "umbriel", true).unwrap();
        assert_eq!(flake_input_state(&back, "umbriel"), Some(true));
    }

    #[test]
    fn off_paths() {
        assert_eq!(off_path("modules/desktop/niri.nix"), "modules/desktop/_niri.nix");
        assert_eq!(off_path("niri.nix"), "_niri.nix");
    }

    #[test]
    fn modules_roundtrip() {
        let repo = temp_repo("mods");
        fs::create_dir_all(repo.join("scripts")).unwrap();
        fs::create_dir_all(repo.join("modules")).unwrap();
        fs::write(repo.join("flake.nix"), FLAKE).unwrap();
        fs::write(repo.join("configuration.nix"), "{}").unwrap();
        fs::write(
            repo.join("scripts/modules.conf"),
            "compositor|mango|modules/mango.nix|off|MangoWM|desc|mangowm\nservices|svc|modules/svc.nix|on|Svc|desc|\n",
        )
        .unwrap();
        fs::write(repo.join("modules/_mango.nix"), "{}").unwrap();
        fs::write(repo.join("modules/svc.nix"), "{}").unwrap();
        assert!(pending_changes(&repo).is_empty());

        let mods = load_modules(&repo);
        modules_snapshot(&repo, &mods).unwrap();
        module_set(&repo, &mods[0], true).unwrap();
        module_set(&repo, &mods[1], false).unwrap();
        assert!(repo.join("modules/mango.nix").is_file() && repo.join("modules/_svc.nix").is_file());
        let p = pending_changes(&repo);
        assert_eq!(p.iter().filter(|x| x.kind == "module").count(), 2);
        assert!(!fingerprint(&repo).is_empty());

        cmd_revert(&repo);
        assert!(repo.join("modules/_mango.nix").is_file() && repo.join("modules/svc.nix").is_file());
        assert_eq!(flake_input_state(&fs::read_to_string(repo.join("flake.nix")).unwrap(), "mangowm"), Some(false));
        assert!(pending_changes(&repo).is_empty());
        let _ = fs::remove_dir_all(&repo);
    }

    #[test]
    fn release_edit() {
        let f = "  inputs = {\n    nixpkgs.url = \"github:NixOS/nixpkgs/nixos-26.05\";\n    # old.url = \"github:NixOS/nixpkgs/nixos-25.11\";\n    nixpkgs-unstable.url = \"github:NixOS/nixpkgs/nixos-unstable\";\n  };\n";
        assert_eq!(release_of(f), "26.05");
        assert_eq!(release_input(f), "nixpkgs");
        assert_eq!(release_next("26.05"), "26.11");
        assert_eq!(release_next("26.11"), "27.05");
        let n = release_replace(f, "26.11");
        assert_eq!(release_of(&n), "26.11");
        assert!(n.contains("nixos-25.11") && n.contains("nixos-unstable") && n.ends_with("};\n"));
        assert!(valid_release("26.11") && !valid_release("26.12") && !valid_release("26.1"));
    }

    #[test]
    fn release_pending() {
        let repo = temp_repo("rel");
        fs::write(repo.join("flake.nix"), "nixpkgs.url = \"github:NixOS/nixpkgs/nixos-26.05\";\n").unwrap();
        fs::write(repo.join("configuration.nix"), "{}").unwrap();
        cmd_release_set(&repo, "26.11");
        let p = pending_changes(&repo);
        assert_eq!(p.iter().filter(|x| x.kind == "release" && x.id == "26.05").count(), 1);
        cmd_revert(&repo);
        assert_eq!(release_of(&fs::read_to_string(repo.join("flake.nix")).unwrap()), "26.05");
        assert!(pending_changes(&repo).is_empty());
        let _ = fs::remove_dir_all(&repo);
    }

    #[test]
    fn gpu_toggle() {
        let cfg = "  imports = [\n    ./modules/hardware/gpu/nvidia.nix\n    #./modules/hardware/gpu/amdgpu.nix\n  ];\n";
        assert_eq!(gpu_of(cfg), "nvidia");
        let a = gpu_toggle_lines(&gpu_toggle_lines(cfg, GPU_NV, false), GPU_AMD, true);
        assert_eq!(gpu_of(&a), "amd");
        assert!(a.contains("    #./modules/hardware/gpu/nvidia.nix\n    ./modules/hardware/gpu/amdgpu.nix"));
        let n = gpu_toggle_lines(&gpu_toggle_lines(cfg, GPU_NV, false), GPU_AMD, false);
        assert_eq!(gpu_of(&n), "none");
    }
}
