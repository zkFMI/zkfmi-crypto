#!/usr/bin/env python3
"""Verify all zkFMI ecosystem repositories, toolchains, manifests, and lockfiles match RELEASE_BOM.toml."""
from pathlib import Path
import re
import subprocess
import sys
import tomllib

import argparse

parser = argparse.ArgumentParser(description="Verify zkFMI ecosystem against RELEASE_BOM.toml")
parser.add_argument("--root", type=Path, default=None, help="Ecosystem root directory containing the 9 repos")
parser.add_argument("--bom", type=Path, default=None, help="Path to RELEASE_BOM.toml")
args = parser.parse_args()

_here = Path(__file__).resolve().parent
if args.root is not None:
    ROOT = args.root.resolve()
elif (_here / "RELEASE_BOM.toml").exists():
    ROOT = _here
elif (_here.parent.parent / "RELEASE_BOM.toml").exists():
    ROOT = _here.parent.parent
else:
    ROOT = _here

BOM_PATH = args.bom.resolve() if args.bom is not None else (ROOT / "RELEASE_BOM.toml")
BOM = tomllib.loads(BOM_PATH.read_text(encoding="utf-8"))
REPOS = BOM["repos"]
ARCHIVES = BOM.get("archives", {})
EXTERNAL = BOM.get("external", {})
EXPECTED_RUST = BOM["toolchain"]["rust"]
RUST_REPOS = [r for r in REPOS if r != "Umbraind"]

ZKFMI_GIT_RE = re.compile(r"^https://github\.com/zkFMI/([^/]+?)(?:\.git)?$")
LOCK_GIT_RE = re.compile(
    r"^git\+([^?#]+?)(?:\?rev=([0-9a-f]{40}))?#([0-9a-f]{40})$"
)
HEX40_RE = re.compile(r"^[0-9a-f]{40}$")

errors: list[str] = []


def norm_git(url: str) -> str:
    return url[:-4] if url.endswith(".git") else url


EXTERNAL_BY_URL = {
    norm_git(spec["git"]): (name, spec["rev"]) for name, spec in EXTERNAL.items()
}


def check_git_pin(rel_path: Path, dep_name: str, git_url: str, rev: str | None, resolved: str | None = None) -> None:
    if not rev or not HEX40_RE.match(rev):
        errors.append(f"{rel_path}: {dep_name} ({git_url}) missing 40-hex rev pin ({rev!r})")
        return
    if resolved is not None and resolved != rev:
        errors.append(f"{rel_path}: {dep_name} locked resolved SHA {resolved[:10]} != requested rev {rev[:10]}")
        return
    m = ZKFMI_GIT_RE.match(git_url)
    if m:
        dep_repo = m.group(1)
        if dep_repo in REPOS and rev == REPOS[dep_repo]:
            return
        if (
            dep_name == "zkfmi-cosnark-trial"
            and dep_repo == "zkfmi-crypto"
            and rev == ARCHIVES.get("zkfmi-cosnark-trial")
        ):
            return
        expected = REPOS.get(dep_repo, "UNKNOWN")[:10]
        errors.append(
            f"{rel_path}: {dep_name} ({dep_repo}) pinned to {rev[:10]} != BOM {expected}"
        )
        return
    ext = EXTERNAL_BY_URL.get(norm_git(git_url))
    if ext is None:
        errors.append(f"{rel_path}: untracked external git dependency {dep_name} ({git_url}@{rev[:10]}) not in RELEASE_BOM.toml [external]")
        return
    ext_name, ext_rev = ext
    if rev != ext_rev:
        errors.append(
            f"{rel_path}: external {dep_name} ({ext_name}) pinned to {rev[:10]} != BOM {ext_rev[:10]}"
        )


def check_dep_table(rel_path: Path, table: dict) -> None:
    for dep_name, spec in table.items():
        if not isinstance(spec, dict):
            continue
        if "path" in spec:
            rel = spec["path"]
            resolved = (ROOT / rel_path.parent / rel).resolve()
            repo_root = (ROOT / rel_path.parts[0]).resolve()
            if not resolved.is_relative_to(repo_root):
                errors.append(f"{rel_path}: cross-repo relative path {rel!r} for {dep_name}")
        git_url = spec.get("git")
        if git_url:
            check_git_pin(rel_path, dep_name, git_url, spec.get("rev"))


def git_tracked_files(repo_dir: Path, filename: str) -> list[Path]:
    out = subprocess.check_output(
        ["git", "-C", str(repo_dir), "ls-files", f"*{filename}"], text=True
    ).splitlines()
    result = []
    for rel in out:
        path = repo_dir / rel
        if path.name != filename:
            continue
        if any(part in ("vendor", ".worktrees", "target") for part in Path(rel).parts):
            continue
        if path.exists():
            result.append(path)
    return sorted(result)


for repo, expected_rev in REPOS.items():
    p = ROOT / repo
    if not (p / ".git").exists():
        errors.append(f"{repo}: missing .git directory")
        continue
    head = subprocess.check_output(["git", "-C", str(p), "rev-parse", "HEAD"], text=True).strip()
    if head != expected_rev:
        errors.append(f"{repo}: HEAD {head[:10]} != BOM {expected_rev[:10]}")
    dirty = subprocess.check_output(["git", "-C", str(p), "status", "--porcelain"], text=True).strip()
    if dirty:
        errors.append(f"{repo}: working tree is dirty ({len(dirty.splitlines())} entries)")
    if not (p / ".github" / "workflows" / "ci.yml").exists():
        errors.append(f"{repo}: missing .github/workflows/ci.yml")
    if not (p / "LICENSE").exists():
        errors.append(f"{repo}: missing LICENSE")

for repo in RUST_REPOS:
    p = ROOT / repo
    tc_candidates = [c for c in (p / "rust-toolchain.toml", p / "rust" / "rust-toolchain.toml") if c.exists()]
    if not tc_candidates:
        errors.append(f"{repo}: missing rust-toolchain.toml")
    else:
        for tc in tc_candidates:
            tc_data = tomllib.loads(tc.read_text(encoding="utf-8"))
            channel = tc_data.get("toolchain", {}).get("channel")
            if channel != EXPECTED_RUST:
                errors.append(f"{tc.relative_to(ROOT)}: channel {channel!r} != BOM {EXPECTED_RUST!r}")

    for cargo_toml in git_tracked_files(p, "Cargo.toml"):
        rel = cargo_toml.relative_to(ROOT)
        data = tomllib.loads(cargo_toml.read_text(encoding="utf-8"))
        for section in ("dependencies", "dev-dependencies", "build-dependencies"):
            if isinstance(data.get(section), dict):
                check_dep_table(rel, data[section])
        ws = data.get("workspace", {})
        if isinstance(ws, dict) and isinstance(ws.get("dependencies"), dict):
            check_dep_table(rel, ws["dependencies"])
        for target_cfg in (data.get("target") or {}).values():
            if isinstance(target_cfg, dict):
                for section in ("dependencies", "dev-dependencies", "build-dependencies"):
                    if isinstance(target_cfg.get(section), dict):
                        check_dep_table(rel, target_cfg[section])
        for _patch_source, patch_table in (data.get("patch") or {}).items():
            if isinstance(patch_table, dict):
                check_dep_table(rel, patch_table)

    for cargo_lock in git_tracked_files(p, "Cargo.lock"):
        rel = cargo_lock.relative_to(ROOT)
        lock_data = tomllib.loads(cargo_lock.read_text(encoding="utf-8"))
        for pkg in lock_data.get("package", []):
            src = pkg.get("source", "")
            if not src.startswith("git+"):
                continue
            m = LOCK_GIT_RE.match(src)
            if not m:
                errors.append(f"{rel}: unparseable git source {src!r} for {pkg.get('name', '?')}")
                continue
            git_url, rev, resolved = m.group(1), m.group(2), m.group(3)
            check_git_pin(rel, pkg.get("name", "?"), git_url, rev, resolved)

if errors:
    print("BOM VERIFICATION FAILED:")
    for e in errors:
        print(" -", e)
    sys.exit(1)

print(
    f"BOM VERIFICATION PASSED: {len(REPOS)} repos clean, Rust {EXPECTED_RUST} matched, "
    f"CI/LICENSE present, 0 cross-repo path deps, 0 manifest/lockfile/external pin drift."
)
