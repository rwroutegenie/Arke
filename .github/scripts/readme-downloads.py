#!/usr/bin/env python3
"""Rewrites the download table in README.md from the newest windows-latest, macos-latest and
linux-latest releases, so every link carries the version in its file name, and the Version and
Published columns say what is really there. Run by .github/workflows/readme-links.yml."""
import json, os, re, subprocess, sys

repo = os.environ["GITHUB_REPOSITORY"]
base = f"https://github.com/{repo}/releases"


def release(tag):
    r = subprocess.run(["gh", "api", f"repos/{repo}/releases/tags/{tag}"], capture_output=True, text=True)
    return json.loads(r.stdout) if r.returncode == 0 else None


def info(tag, os_name):
    rel = release(tag)
    if not rel:
        return None, "", "", {}
    names = {a["name"]: a["browser_download_url"] for a in rel["assets"]}
    version = ""
    for n in names:
        m = re.match(rf"Routgenie-Explorer-(.+?)-{os_name}-", n)
        if m:
            version = m.group(1)
            break
    return rel, version, rel["published_at"][:10], names


def link(label, names, suffix):
    for n, url in names.items():
        if n.endswith(suffix):
            return f"[{label}]({url})"
    return None


rows = []
rel, v, d, n = info("windows-latest", "windows")
parts = [link("Installer x64", n, "-windows-x64-setup.exe"), link("Installer ARM64", n, "-windows-arm64-setup.exe"),
         link("Portable x64", n, "-windows-x64.exe"), link("Portable ARM64", n, "-windows-arm64.exe")]
rows.append(("**Windows**", " · ".join(p for p in parts if p) or f"[Releases]({base})", v or "building", d or "-"))

rel, v, d, n = info("macos-latest", "macos")
parts = [link("**.dmg**", n, ".dmg"), link(".zip", n, ".zip"), "[How to open it](#macos)"]
rows.append(("**macOS** (Apple silicon)", " · ".join(p for p in parts if p) if n else f"[Releases]({base}) (build in progress)",
             v or "building", d or "-"))

rel, v, d, n = info("linux-latest", "linux")
def arch(a):
    ps = [link(l, n, f"-linux-{a}{s}") for l, s in ((".deb", ".deb"), (".rpm", ".rpm"), ("Arch", ".pkg.tar.zst"), (".tar.gz", ".tar.gz"))]
    return f"{a}: " + " · ".join(p for p in ps if p)
rows.append(("**Linux**", f"{arch('x86_64')} <br> {arch('aarch64')}" if n else f"[Releases]({base})", v or "building", d or "-"))

table = "| Platform | Download | Version | Published |\n| --- | --- | --- | --- |\n"
table += "\n".join(f"| {a} | {b} | {c} | {e} |" for a, b, c, e in rows)
s = open("README.md", encoding="utf-8", newline="").read()
new = re.sub(r"(<!-- downloads:start -->\n).*?(\n<!-- downloads:end -->)", lambda m: m.group(1) + table + m.group(2), s, flags=re.S)
if new == s:
    print("README.md is up to date")
    sys.exit(0)
open("README.md", "w", encoding="utf-8", newline="").write(new)
print("README.md updated")
