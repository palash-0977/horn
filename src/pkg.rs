//! Horn's package manager: like pip, with parallel downloads and a cache.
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

// small "name version" files
fn read(path: &Path, sep: &str) -> BTreeMap<String, String> {
    fs::read_to_string(path).unwrap_or_default().lines().filter_map(|l| l.trim().split_once(sep)).map(|(a, b)| (a.into(), b.into())).collect()
}
fn write(path: &Path, map: &BTreeMap<String, String>, sep: &str) -> Result<(), String> {
    let text: String = map.iter().map(|(a, b)| format!("{a}{sep}{b}\n")).collect();
    fs::write(path, text).map_err(|e| e.to_string())
}
fn installed_file() -> PathBuf { Path::new(FOLDER).join("installed.txt") }

pub fn install(names: &[&str]) -> Result<i32, String> {
    let start = Instant::now();
    let mut requirements = read(Path::new("packages.txt"), "==");
    let from_file: Vec<String> = requirements.iter().map(|(n, v)| format!("{n}=={v}")).collect();
    let wanted: Vec<&str> = if names.is_empty() { from_file.iter().map(String::as_str).collect() } else { names.to_vec() };
    if wanted.is_empty() { return Err("nothing to install. Use  horn install <name>".into()); }
    let all = index()?;
    let mut picked = BTreeMap::new();
    for w in &wanted { choose(w, &all, &mut picked)?; }
    fs::create_dir_all(FOLDER).map_err(|e| e.to_string())?;
    let dir = cache()?;
    let list: Vec<&Package> = picked.values().collect();
    let mut installed = read(&installed_file(), " ");
    let mut failed = vec![];
    // up to 8 downloads at the same time
    for group in list.chunks(8) {
        let results: Vec<_> = thread::scope(|s| {
            let jobs: Vec<_> = group.iter().map(|p| s.spawn(|| fetch(p, &dir))).collect();
            jobs.into_iter().map(|j| j.join().unwrap_or_else(|_| Err("download stopped".into()))).collect()
        });
        for (p, result) in group.iter().zip(results) {
            match result {
                Ok(cached) => {
                    println!("  + {} {}{}", p.name, p.version, if cached { " (cached)" } else { "" });
                    installed.insert(p.name.clone(), p.version.clone());
                }
                Err(e) => failed.push(e),
            }
        }
    }
    write(&installed_file(), &installed, " ")?;
    if !failed.is_empty() { return Err(failed.join("\n")); }
    for w in names {
        let name = w.split("==").next().unwrap_or(w);
        requirements.insert(name.into(), picked[name].version.clone());
    }
    write(Path::new("packages.txt"), &requirements, "==")?;
    println!("Installed {} package(s) in {:.2}s", list.len(), start.elapsed().as_secs_f64());
    Ok(0)
}

pub fn uninstall(name: &str) -> Result<i32, String> {
    let mut installed = read(&installed_file(), " ");
    if !valid(name) || installed.remove(name).is_none() { return Err(format!("'{name}' is not installed")); }
    let _ = fs::remove_file(Path::new(FOLDER).join(format!("{name}.horn")));
    write(&installed_file(), &installed, " ")?;
    let mut requirements = read(Path::new("packages.txt"), "==");
    requirements.remove(name);
    write(Path::new("packages.txt"), &requirements, "==")?;
    println!("Removed {name}");
    Ok(0)
}

pub fn list() -> Result<i32, String> {
    for (name, version) in read(&installed_file(), " ") { println!("{name} {version}"); }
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