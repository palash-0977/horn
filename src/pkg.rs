//! Horn's package manager: like pip, with parallel downloads and a cache.
use crate::anim;
use std::{collections::BTreeMap, env, fs, path::{Path, PathBuf}, process::Command, thread, time::Instant};

const INDEX: &str = "https://raw.githubusercontent.com/palash-0977/horn-packages/main/index.txt";
const FOLDER: &str = "horn_packages";

#[derive(Clone)]
struct Package { name: String, version: String, url: String, needs: Vec<String> }

fn valid(s: &str) -> bool {
    !s.is_empty() && !s.starts_with('.') && !s.starts_with('-') && s.chars().all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c))
}

fn curl(url: &str, to: &Path) -> Result<(), String> {
    let status = Command::new("curl").args(["-sS", "-f", "-L", "--proto", "=https", "--proto-redir", "=https", "--max-time", "30", "-o"])
        .arg(to).arg(url).status().map_err(|_| "curl was not found".to_string())?;
    if status.success() { Ok(()) } else { Err(format!("could not download {url}")) }
}

// the list of all packages: "name version address needed,packages"
fn index() -> Result<Vec<Package>, String> {
    let source = env::var("HORN_INDEX").unwrap_or_else(|_| INDEX.into());
    let (text, local) = if source.starts_with("https://") {
        let tmp = env::temp_dir().join(format!("horn-index-{}.txt", std::process::id()));
        curl(&source, &tmp)?;
        let text = fs::read_to_string(&tmp).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(tmp);
        (text, None)
    } else {
        let text = fs::read_to_string(&source).map_err(|e| format!("cannot read {source}: {e}"))?;
        (text, Path::new(&source).parent().map(Path::to_path_buf))
    };
    let mut out = vec![];
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let p: Vec<&str> = line.split_whitespace().collect();
        if p.len() < 3 || !valid(p[0]) || !valid(p[1]) { return Err(format!("bad line in the package list: {line}")); }
        // a local list (for testing) may use file names next to it
        let url = match &local {
            Some(dir) if !p[2].starts_with("https://") => dir.join(p[2]).display().to_string(),
            _ if p[2].starts_with("https://") => p[2].to_string(),
            _ => return Err(format!("package addresses must start with https:// ({})", p[0])),
        };
        let needs = p.get(3).map(|n| n.split(',').map(String::from).collect()).unwrap_or_default();
        out.push(Package { name: p[0].into(), version: p[1].into(), url, needs });
    }
    Ok(out)
}

fn newest(v: &str) -> Vec<u64> { v.split('.').map(|x| x.parse().unwrap_or(0)).collect() }

// picks "name" or "name==1.0.0", then everything it needs
fn choose(wanted: &str, all: &[Package], picked: &mut BTreeMap<String, Package>) -> Result<(), String> {
    let (name, version) = wanted.split_once("==").map(|(n, v)| (n, Some(v))).unwrap_or((wanted, None));
    let found = all.iter().filter(|p| p.name == name && version.map_or(true, |v| p.version == v))
        .max_by_key(|p| newest(&p.version)).ok_or(format!("package '{wanted}' was not found. Try  horn search"))?;
    if let Some(old) = picked.get(name) {
        if version.is_some() && old.version != found.version { return Err(format!("two versions of '{name}' are needed")); }
        return Ok(());
    }
    picked.insert(name.into(), found.clone());
    for need in &found.needs { choose(need, all, picked)?; }
    Ok(())
}

fn cache() -> Result<PathBuf, String> {
    let home = env::var("HOME").or_else(|_| env::var("USERPROFILE")).map_err(|_| "cannot find your home folder")?;
    let dir = Path::new(&home).join(".horn").join("cache");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

// a published version never changes, so a cached copy is used without downloading
fn fetch(p: &Package, dir: &Path) -> Result<bool, String> {
    let target = Path::new(FOLDER).join(format!("{}.horn", p.name));
    let error = |e: std::io::Error| format!("{}: {e}", p.name);
    if !p.url.starts_with("https://") {
        fs::copy(&p.url, target).map_err(error)?;
        return Ok(false);
    }
    let saved = dir.join(format!("{}-{}.horn", p.name, p.version));
    let cached = saved.exists();
    if !cached {
        let part = dir.join(format!("{}-{}.{}.part", p.name, p.version, std::process::id()));
        curl(&p.url, &part)?;
        fs::rename(&part, &saved).map_err(error)?;
    }
    fs::copy(&saved, target).map_err(error)?;
    Ok(cached)
}

// horn.json and installed.json hold  "dependencies": { "name": "version" }
fn block(text: &str) -> Option<(usize, usize)> {
    let key = text.find("\"dependencies\"")?;
    let open = key + text[key..].find('{')?;
    let close = open + text[open..].find('}')?;
    Some((open, close))
}
fn read(path: &Path) -> Result<BTreeMap<String, String>, String> {
    let Ok(text) = fs::read_to_string(path) else { return Ok(BTreeMap::new()) };
    let text = text.trim_start_matches('\u{feff}').trim();
    if !text.starts_with('{') || !text.ends_with('}') { return Err(format!("{} is not valid JSON", path.display())); }
    let Some((open, close)) = block(text) else { return Ok(BTreeMap::new()) };
    let mut map = BTreeMap::new();
    for pair in text[open + 1..close].split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let quoted = |s: &str| s.trim().strip_prefix('"').and_then(|s| s.strip_suffix('"')).filter(|s| valid(s)).map(String::from);
        match pair.split_once(':').and_then(|(a, b)| Some((quoted(a)?, quoted(b)?))) {
            Some((name, version)) => { map.insert(name, version); }
            None => return Err(format!("{}: cannot read  {pair}", path.display())),
        }
    }
    Ok(map)
}
// only the dependencies block is changed, so your other settings are kept
fn write(path: &Path, map: &BTreeMap<String, String>) -> Result<(), String> {
    let lines: Vec<String> = map.iter().map(|(a, b)| format!("    \"{a}\": \"{b}\"")).collect();
    let deps = if lines.is_empty() { "{}".to_string() } else { format!("{{\n{}\n  }}", lines.join(",\n")) };
    let old = fs::read_to_string(path).unwrap_or_default();
    let old = old.trim_start_matches('\u{feff}').trim();
    let text = match block(old) {
        Some((open, close)) => format!("{}{deps}{}", &old[..open], &old[close + 1..]),
        None => {
            let rest = old.strip_prefix('{').and_then(|s| s.strip_suffix('}')).map(str::trim).unwrap_or("");
            let comma = if rest.is_empty() { "" } else { ",\n  " };
            format!("{{\n  \"dependencies\": {deps}{comma}{rest}\n}}")
        }
    };
    fs::write(path, text + "\n").map_err(|e| e.to_string())
}
fn installed_file() -> PathBuf { Path::new(FOLDER).join("installed.json") }
const PROJECT: &str = "horn.json";

pub fn install(names: &[&str]) -> Result<i32, String> {
    let quiet = names.contains(&"--quiet");
    let names: Vec<&str> = names.iter().copied().filter(|n| *n != "--quiet").collect();
    let names = names.as_slice();
    let animate = !quiet && anim::on();
    let start = Instant::now();
    let mut requirements = read(Path::new(PROJECT))?;
    let from_file: Vec<String> = requirements.iter().map(|(n, v)| format!("{n}=={v}")).collect();
    let wanted: Vec<&str> = if names.is_empty() { from_file.iter().map(String::as_str).collect() } else { names.to_vec() };
    if wanted.is_empty() { return Err("nothing to install. Use  horn install <name>".into()); }
    if animate { anim::banner(); }
    let all = thread::scope(|s| {
        let job = s.spawn(index);
        if animate { anim::spin("Reading the package list", || job.is_finished()); }
        job.join().unwrap_or_else(|_| Err("could not read the package list".into()))
    })?;
    let mut picked = BTreeMap::new();
    for w in &wanted { choose(w, &all, &mut picked)?; }
    fs::create_dir_all(FOLDER).map_err(|e| e.to_string())?;
    let dir = cache()?;
    let list: Vec<&Package> = picked.values().collect();
    let mut installed = read(&installed_file())?;
    let mut failed = vec![];
    // up to 8 downloads at the same time
    for group in list.chunks(8) {
        let results: Vec<_> = thread::scope(|s| {
            let jobs: Vec<_> = group.iter().map(|p| s.spawn(|| fetch(p, &dir))).collect();
            if animate {
                let labels: Vec<String> = group.iter().map(|p| p.name.clone()).collect();
                anim::bars(&labels, |i| jobs[i].is_finished());
            }
            jobs.into_iter().map(|j| j.join().unwrap_or_else(|_| Err("download stopped".into()))).collect()
        });
        for (p, result) in group.iter().zip(results) {
            match result {
                Ok(cached) => {
                    if !quiet { println!("  + {} {}{}", p.name, p.version, if cached { " (cached)" } else { "" }); }
                    installed.insert(p.name.clone(), p.version.clone());
                }
                Err(e) => failed.push(e),
            }
        }
    }
    write(&installed_file(), &installed)?;
    if !failed.is_empty() { return Err(failed.join("\n")); }
    for w in names {
        let name = w.split("==").next().unwrap_or(w);
        requirements.insert(name.into(), picked[name].version.clone());
    }
    write(Path::new(PROJECT), &requirements)?;
    let message = format!("Installed {} package(s) in {:.2}s", list.len(), start.elapsed().as_secs_f64());
    if animate { anim::finish(&message); } else { println!("{message}"); }
    Ok(0)
}

pub fn uninstall(name: &str) -> Result<i32, String> {
    let mut installed = read(&installed_file())?;
    if !valid(name) || installed.remove(name).is_none() { return Err(format!("'{name}' is not installed")); }
    let _ = fs::remove_file(Path::new(FOLDER).join(format!("{name}.horn")));
    write(&installed_file(), &installed)?;
    let mut requirements = read(Path::new(PROJECT))?;
    requirements.remove(name);
    write(Path::new(PROJECT), &requirements)?;
    println!("Removed {name}");
    Ok(0)
}

pub fn list() -> Result<i32, String> {
    for (name, version) in read(&installed_file())? { println!("{name} {version}"); }
    Ok(0)
}

pub fn search(word: &str) -> Result<i32, String> {
    let mut found = BTreeMap::new();
    for p in index()?.into_iter().filter(|p| p.name.contains(word)) {
        let best = found.entry(p.name).or_insert_with(|| p.version.clone());
        if newest(&p.version) > newest(best) { *best = p.version; }
    }
    if found.is_empty() { println!("No packages found"); }
    for (name, version) in found { println!("{name} {version}"); }
    Ok(0)
}