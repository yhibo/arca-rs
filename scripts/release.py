#!/usr/bin/env python3
"""Prepare a signed SemVer release for arca-rs (root SDK or workspace crate).

Defaults to --dry-run. Pass --execute to modify files, commit, and tag locally.
Never pushes automatically unless --push is also passed.
"""

from __future__ import annotations

import argparse
from datetime import date
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
SEMVER_RE = re.compile(
    r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)"
    r"(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?"
    r"(?:\+([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?$"
)
ALLOWLIST = {
    "arca-rs": ROOT / "Cargo.toml",
    "arca-rs-documents": ROOT / "crates/arca-rs-documents/Cargo.toml",
    "arca-rs-invoicing": ROOT / "crates/arca-rs-invoicing/Cargo.toml",
    "arca-rs-pdf": ROOT / "crates/arca-rs-pdf/Cargo.toml",
    "arca-rs-postgres": ROOT / "crates/arca-rs-postgres/Cargo.toml",
    "arca-rs-sqlx": ROOT / "crates/arca-rs-sqlx/Cargo.toml",
    "arca-rs-workflows": ROOT / "crates/arca-rs-workflows/Cargo.toml",
    "arca-rs-registry": ROOT / "crates/arca-rs-registry/Cargo.toml",
    "arca-rs-checks": ROOT / "crates/arca-rs-checks/Cargo.toml",
}
WORKSPACE_ALL = [*ALLOWLIST.values(), ROOT / "tools/arca-rs-cli/Cargo.toml"]


def run(cmd: list[str], *, check: bool = True, capture: bool = True) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        cmd,
        cwd=ROOT,
        text=True,
        check=check,
        capture_output=capture,
    )


def git(*args: str, check: bool = True) -> str:
    return run(["git", *args], check=check).stdout.strip()


def validate_git_state(*, allow_branch: bool, allow_dirty: bool, tag: str) -> None:
    branch = git("rev-parse", "--abbrev-ref", "HEAD")
    if not allow_branch and branch != "main":
        raise SystemExit(f"Release must run from 'main' (currently on '{branch}'). Pass --allow-branch to override.")
    if not allow_dirty and git("status", "--porcelain"):
        raise SystemExit("Working tree is not clean. Commit or stash changes before preparing a release.")
    if git("tag", "-l", tag):
        raise SystemExit(f"Tag '{tag}' already exists locally.")
    for key, expected in (("gpg.format", "ssh"), ("commit.gpgsign", "true"), ("tag.gpgsign", "true")):
        actual = git("config", "--get", key, check=False)
        if actual != expected:
            raise SystemExit(f"Expected git config {key}={expected!r}, got {actual!r}.")
    if not git("config", "--get", "user.signingkey", check=False):
        raise SystemExit("git user.signingkey is not configured.")


def bump_package_version(manifest: Path, new_version: str) -> tuple[str, str]:
    text = manifest.read_text(encoding="utf-8")
    data = tomllib.loads(text)
    old_version = data["package"]["version"]
    updated, count = re.subn(
        r'(?m)^(\[package\][\s\S]*?^version\s*=\s*")[^"]+(")',
        rf"\g<1>{new_version}\g<2>",
        text,
        count=1,
    )
    if count != 1:
        raise SystemExit(f"Could not update [package].version in {manifest}")
    return old_version, updated


def bump_citation(path: Path, new_version: str) -> str | None:
    if not path.exists():
        return None
    text = path.read_text(encoding="utf-8")
    today = date.today().isoformat()
    text = re.sub(r'(?m)^version:\s*.*$', f'version: "{new_version}"', text, count=1)
    text = re.sub(r'(?m)^date-released:\s*.*$', f'date-released: "{today}"', text, count=1)
    return text


def generate_changelog_section(tag: str, version: str) -> str:
    today = date.today().isoformat()
    if shutil.which("git-cliff"):
        proc = run(["git-cliff", "--unreleased", "--tag", tag, "--strip", "all"], check=False)
        if proc.returncode == 0 and proc.stdout.strip():
            return proc.stdout.strip() + "\n"
    last_tag = git("describe", "--tags", "--abbrev=0", "--match", "v*", check=False)
    rev_range = f"{last_tag}..HEAD" if last_tag else "HEAD"
    raw = git("log", "--no-merges", "--format=%h %s", rev_range, check=False)
    lines = [f"## [{version}] - {today}", ""]
    if raw:
        for row in raw.splitlines():
            sha, _, subject = row.partition(" ")
            if subject.startswith("chore(release)"):
                continue
            lines.append(f"- {subject} (`{sha}`)")
    else:
        lines.append("- Maintenance release.")
    lines.append("")
    return "\n".join(lines)


def update_changelog(changelog_path: Path, tag: str, version: str) -> str:
    today = date.today().isoformat()
    text = changelog_path.read_text(encoding="utf-8") if changelog_path.exists() else "# Changelog\n\n## Unreleased\n"
    # If there is curated content under "## Unreleased" or "## [Unreleased]", promote it.
    unreleased_re = re.compile(r"(?m)^## \[?Unreleased\]?\s*$")
    match = unreleased_re.search(text)
    if match:
        rest = text[match.end() :]
        next_heading = re.search(r"(?m)^## ", rest)
        unreleased_body = rest[: next_heading.start()] if next_heading else rest
        tail = rest[next_heading.start() :] if next_heading else ""
        if unreleased_body.strip():
            promoted = f"## [{version}] - {today}\n\n{unreleased_body.strip()}\n\n"
            return text[: match.start()] + "## [Unreleased]\n\n" + promoted + tail
        section = generate_changelog_section(tag, version)
        return text[: match.start()] + "## [Unreleased]\n\n" + section + "\n" + tail
    section = generate_changelog_section(tag, version)
    return f"# Changelog\n\n## [Unreleased]\n\n{section}\n" + text


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version", help="SemVer version without leading v (e.g. 0.2.0 or 0.2.0-rc.1)")
    parser.add_argument(
        "--package",
        default="arca-rs",
        choices=sorted(ALLOWLIST),
        help="Package to release (default: arca-rs)",
    )
    parser.add_argument(
        "--workspace",
        action="store_true",
        help="Bump version across all workspace manifests together (only valid with --package arca-rs)",
    )
    parser.add_argument(
        "--tag-only",
        action="store_true",
        help="Do not edit files; verify manifest already matches version and create the signed annotated tag on HEAD",
    )
    parser.add_argument("--execute", action="store_true", help="Apply changes (default is dry-run)")
    parser.add_argument("--push", action="store_true", help="Push branch and signed tag to origin after --execute")
    parser.add_argument("--allow-branch", action="store_true", help="Allow running from a branch other than main")
    parser.add_argument("--allow-dirty", action="store_true", help="Skip clean worktree check (for dry-run inspection)")
    args = parser.parse_args()

    if not SEMVER_RE.fullmatch(args.version):
        raise SystemExit(f"Invalid SemVer version: {args.version!r}")
    if args.workspace and args.package != "arca-rs":
        raise SystemExit("--workspace can only be used with --package arca-rs")
    if args.push and not args.execute:
        raise SystemExit("--push requires --execute")

    tag = f"v{args.version}" if args.package == "arca-rs" else f"{args.package}-v{args.version}"
    validate_git_state(
        allow_branch=args.allow_branch or not args.execute,
        allow_dirty=args.allow_dirty or not args.execute,
        tag=tag,
    )

    targets = WORKSPACE_ALL if args.workspace else [ALLOWLIST[args.package]]
    manifest_updates: list[tuple[Path, str, str]] = []
    for manifest in targets:
        old_v, new_text = bump_package_version(manifest, args.version)
        manifest_updates.append((manifest, old_v, new_text))

    if args.tag_only:
        current = tomllib.loads(ALLOWLIST[args.package].read_text(encoding="utf-8"))["package"]["version"]
        if current != args.version:
            raise SystemExit(
                f"--tag-only requires {ALLOWLIST[args.package].relative_to(ROOT)} version to be {args.version}, found {current}"
            )
        print(f"Plan (tag-only): create signed tag '{tag}' on HEAD ({git('rev-parse', '--short', 'HEAD')})")
        if not args.execute:
            print("Dry run complete. Re-run with --execute to create the signed tag.")
            return
        run(["git", "tag", "-s", tag, "-m", f"{args.package} {args.version}"], capture=False)
        run(["git", "verify-tag", tag], capture=False)
        if args.push:
            run(["git", "push", "origin", tag], capture=False)
        else:
            print(f"\nSigned tag ready. Push with:\n  git push origin {tag}")
        return

    print(f"Release plan for {args.package} -> {args.version} (tag: {tag}):")
    for manifest, old_v, _ in manifest_updates:
        print(f"  - {manifest.relative_to(ROOT)}: {old_v} -> {args.version}")
    if args.package == "arca-rs":
        print("  - CHANGELOG.md: promote Unreleased / append release notes")
        if (ROOT / "CITATION.cff").exists():
            print("  - CITATION.cff: update version and date-released")
    print("  - Cargo.lock: refresh workspace lockfile")
    print(f"  - git commit -S -m 'chore(release): prepare {tag}'")
    print(f"  - git tag -s {tag} -m '{args.package} {args.version}'")

    if not args.execute:
        print("\nDry run complete. No files were modified. Re-run with --execute to apply.")
        return

    for manifest, _, new_text in manifest_updates:
        manifest.write_text(new_text, encoding="utf-8")

    if args.package == "arca-rs":
        changelog = ROOT / "CHANGELOG.md"
        changelog.write_text(update_changelog(changelog, tag, args.version), encoding="utf-8")
        citation_path = ROOT / "CITATION.cff"
        citation_text = bump_citation(citation_path, args.version)
        if citation_text is not None:
            citation_path.write_text(citation_text, encoding="utf-8")

    # Refresh Cargo.lock strictly offline so dependency graph stays frozen.
    run(["cargo", "metadata", "--offline", "--format-version", "1"])

    changed_paths = [str(m.relative_to(ROOT)) for m, _, _ in manifest_updates] + ["Cargo.lock"]
    if args.package == "arca-rs":
        changed_paths.append("CHANGELOG.md")
        if (ROOT / "CITATION.cff").exists():
            changed_paths.append("CITATION.cff")

    run(["git", "add", "--", *changed_paths], capture=False)
    run(["git", "commit", "-S", "-m", f"chore(release): prepare {tag}"], capture=False)
    run(["git", "tag", "-s", tag, "-m", f"{args.package} {args.version}"], capture=False)
    run(["git", "verify-commit", "HEAD"], capture=False)
    run(["git", "verify-tag", tag], capture=False)

    if args.push:
        run(["git", "push", "origin", "HEAD", tag], capture=False)
    else:
        print(f"\nSigned release commit and tag ready. Push with:\n  git push origin main {tag}")


if __name__ == "__main__":
    main()
