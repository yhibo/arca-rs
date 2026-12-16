#!/usr/bin/env python3
"""Prepare a signed arca-rs release. Only --execute writes to the repository."""

import argparse
from datetime import date
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tomllib
from urllib.request import Request, urlopen

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[1]
SIGNERS = ROOT / ".github/release-signers"
# Pin both login and immutable account ID for GitHub-signed squash commits.
REPOSITORY = "yhibo/arca-rs"
REPOSITORY_ID = 1494901212
MAINTAINER_ID = 93679972
WEB_FLOW_ID = 19864447
MANIFESTS = {
    "arca-rs": "Cargo.toml",
    "arca-rs-checks": "crates/arca-rs-checks/Cargo.toml",
    "arca-rs-documents": "crates/arca-rs-documents/Cargo.toml",
    "arca-rs-invoicing": "crates/arca-rs-invoicing/Cargo.toml",
    "arca-rs-pdf": "crates/arca-rs-pdf/Cargo.toml",
    "arca-rs-postgres": "crates/arca-rs-postgres/Cargo.toml",
    "arca-rs-registry": "crates/arca-rs-registry/Cargo.toml",
    "arca-rs-sqlx": "crates/arca-rs-sqlx/Cargo.toml",
    "arca-rs-workflows": "crates/arca-rs-workflows/Cargo.toml",
    "arca-rs-cli": "tools/arca-rs-cli/Cargo.toml",
}
CLI_SOURCE = "tools/arca-rs-cli/src/main.rs"
SDK_REQUIREMENT = r'^(const SDK_REQUIREMENT: &str = ")[^"]+'
NUMBER = r"(?:0|[1-9][0-9]*)"
IDENT = rf"(?:{NUMBER}|[0-9]*[A-Za-z-][A-Za-z0-9-]*)"
VERSION = rf"{NUMBER}\.{NUMBER}\.{NUMBER}(?:-{IDENT}(?:\.{IDENT})*)?"


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def github(path):
    """Use the read-only workflow token in Actions and public HTTPS locally."""
    if os.environ.get("GITHUB_ACTIONS") == "true":
        if os.environ.get("GITHUB_REPOSITORY") != REPOSITORY:
            raise SystemExit("Unexpected repository for release verification")
        return json.loads(subprocess.check_output(["gh", "api", "--hostname", "github.com", path]))
    url = "https://api.github.com/" + path
    request = Request(url, headers={"Accept": "application/vnd.github+json",
                                    "User-Agent": f"release-check (https://github.com/{REPOSITORY})"})
    with urlopen(request, timeout=20) as response:
        if response.geturl() != url:
            raise SystemExit("Unexpected redirect during GitHub verification")
        return json.load(response)


def maintainer(user):
    return user["login"] == REPOSITORY.split("/")[0] and user["id"] == MAINTAINER_ID


def merged_to_main(pull, sha):
    base = pull["base"]
    return (
        pull["state"] == "closed" and pull["merged_at"] and pull["merge_commit_sha"] == sha
        and base["ref"] == "main" and base["repo"]["full_name"] == REPOSITORY
        and base["repo"]["id"] == REPOSITORY_ID and maintainer(pull["user"])
    )


def verify_github_commit(sha, header):
    """Accept only a GitHub-verified web-flow signature on this exact commit."""
    if not re.fullmatch(r"[a-f0-9]{40}", sha):
        raise SystemExit("Expected the full commit SHA")
    path = f"repos/{REPOSITORY}/commits/{sha}"
    try:
        record = github(path + "?per_page=1")
        commit = record["commit"]
        verification = commit["verification"]
        signature = verification["signature"].rstrip("\n")
        valid = (
            record["sha"] == sha
            and record["url"] == "https://api.github.com/" + path
            and maintainer(record["author"])
            and record["committer"]["login"] == "web-flow"
            and record["committer"]["id"] == WEB_FLOW_ID
            and commit["committer"]["name"] == "GitHub"
            and commit["committer"]["email"] == "noreply@github.com"
            and len(record["parents"]) == 1
            and verification["verified"] is True
            and verification["reason"] == "valid"
            and signature.startswith("-----BEGIN PGP SIGNATURE-----\n")
            and signature.endswith("\n-----END PGP SIGNATURE-----")
            and "\ngpgsig " + signature.replace("\n", "\n ") + "\n" in "\n" + header + "\n"
            and any(merged_to_main(pr, sha) for pr in github(path + "/pulls"))
        )
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError, TypeError, AttributeError) as exc:
        raise SystemExit(f"Could not verify GitHub commit {sha}") from exc
    if not valid:
        raise SystemExit(f"Rejected GitHub commit {sha}")


def verify_signature(kind, ref):
    # Select the verifier by signature format. A failed SSH check never falls back.
    obj = git("cat-file", "-p", ref)
    marker = "-----BEGIN SSH SIGNATURE-----"
    if kind == "commit":
        header = obj.partition("\n\n")[0]
        signatures = [line for line in header.splitlines() if line.startswith("gpgsig ")]
        if signatures == ["gpgsig -----BEGIN PGP SIGNATURE-----"]:
            verify_github_commit(git("rev-parse", "--verify", ref + "^{commit}"), header)
            return
        valid = signatures == ["gpgsig " + marker]
    else:
        valid = obj.endswith("-----END SSH SIGNATURE-----") and marker in obj
    if not valid:
        raise SystemExit(f"Missing SSH signature on {ref}")
    git("-c", f"gpg.ssh.allowedSignersFile={SIGNERS}", "-c",
        "gpg.minTrustLevel=fully", f"verify-{kind}", ref)


def read(path):
    return Path(path).read_text(encoding="utf-8")


def replace_one(text, pattern, replacement):
    result, count = re.subn(pattern, lambda match: match[1] + replacement, text, flags=re.M)
    if count != 1:
        raise SystemExit(f"Expected exactly one match for {pattern!r}, found {count}")
    return result


def lock_version(text, package, version):
    # Touch local packages only. Preserve every external checksum and resolution.
    pattern = rf'(\[\[package\]\]\nname = "{re.escape(package)}"\nversion = ")[^"]+(?="\n(?!source = ))'
    return replace_one(text, pattern, version)


def check_versions(packages, version):
    lock = read("Cargo.lock")
    for package in packages:
        manifest = tomllib.loads(read(MANIFESTS[package]))["package"]
        if (manifest["name"], manifest["version"]) != (package, version):
            raise SystemExit(f"{package} does not match {version}")
        if lock_version(lock, package, version) != lock:
            raise SystemExit(f"Stale Cargo.lock for {package}")
    if "arca-rs-cli" in packages and "-" not in version:
        # The CLI has its own release tag and can advance independently of the SDK.
        cli = tomllib.loads(read(MANIFESTS["arca-rs-cli"]))
        sdk = cli["dependencies"]["arca-rs"]["version"]
        source = read(CLI_SOURCE)
        if replace_one(source, SDK_REQUIREMENT, sdk) != source:
            raise SystemExit("CLI manifest generator disagrees with the SDK dependency")


def changelog(tag, version):
    text = read("CHANGELOG.md")
    heading = re.search(r"^## (?:[0-9.]+ · )?\[?Unreleased\]?[ \t]*$", text, re.M)
    if not heading:
        raise SystemExit("Missing Unreleased heading in CHANGELOG.md")
    remaining = text[heading.end():]
    next_section = re.search("^## ", remaining, re.M)
    split = next_section.start() if next_section else len(remaining)
    curated = remaining[:split].strip()
    if curated:
        section = f"## [{version}] - {date.today().isoformat()}\n\n{curated}"
    else:
        if not shutil.which("git-cliff"):
            raise SystemExit("Install git-cliff 2.14.2 to generate release notes")
        section = subprocess.check_output(
            ["git-cliff", "--use-branch-tags", "--unreleased", "--tag", tag, "--strip", "all"],
            text=True,
        ).strip()
        if not section.startswith(f"## [{version}]"):
            raise SystemExit("Review git-cliff output before releasing")
    return (text[:heading.start()] + "## [Unreleased]\n\n" + section + "\n\n"
            + remaining[split:]).rstrip() + "\n"


def members(package):
    return [package, "arca-rs-cli"] if package == "arca-rs" else [package]


def prefix(package):
    return "v" if package == "arca-rs" else f"{package}-v"


def update_site(changes, version):
    # Keep the demo project's own version and historical migration notes intact.
    if "-" in version:
        return
    old = re.search(r'"version": "([0-9.]+)"', read("site/index.html"))[1]
    for path in (
        "site/index.html", "site/en/index.html", "site/cli/index.html", "site/en/cli/index.html",
        "site/llms.txt", "site/assets/guide.js",
    ):
        text = read(path)
        for prefix in ('"version": "', '/arca-rs/', '/blob/v', '/tree/v', '/tag/v',
                       '>v', 'arca-rs = <span class="str">"', 'arca-rs = { version = "'):
            text = text.replace(prefix + old, prefix + version)
        if path.endswith("llms.txt"):
            text = text.replace(f"Version {old} supports", f"Version {version} supports")
        if version not in text:
            raise SystemExit(f"Check stable version references in {path}")
        changes[path] = text


def prepare(packages, version, tag):
    changes = {}
    lock = read("Cargo.lock")
    for package in packages:
        path = MANIFESTS[package]
        changes[path] = replace_one(read(path), r'^(version\s*=\s*")[^"]+', version)
        lock = lock_version(lock, package, version)
    changes["Cargo.lock"] = lock
    # Cargo requires local path dependencies to satisfy their declared versions.
    for path in MANIFESTS.values():
        text = changes.get(path, read(path))
        for package in packages:
            pattern = rf'^(\s*{re.escape(package)}\s*=\s*\{{(?=[^}}]*\bpath\s*=)[^}}]*\bversion\s*=\s*")[^"]+'
            text = re.sub(pattern, lambda m: m[1] + version, text, flags=re.M)
        changes[path] = text
    if tag.startswith("v"):
        if "-" not in version:
            changes[CLI_SOURCE] = replace_one(read(CLI_SOURCE), SDK_REQUIREMENT, version)
        changes["CHANGELOG.md"] = changelog(tag, version)
        citation = replace_one(read("CITATION.cff"), r"^(version: ).*$", f'"{version}"')
        released = f'date-released: "{date.today().isoformat()}"'
        if "date-released:" in citation:
            citation = re.sub("^date-released: .*$", released, citation, flags=re.M)
        else:
            citation += released + "\n"
        changes["CITATION.cff"] = citation
        update_site(changes, version)
    return {path: data for path, data in changes.items() if data != read(path)}


def commit(changes, tag, packages, version):
    before = git("rev-parse", "HEAD")
    originals = {path: Path(path).read_bytes() for path in changes}
    try:
        for path, data in changes.items():
            Path(path).write_text(data, encoding="utf-8")
        check_versions(packages, version)
        subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked", "--offline"],
                       stdout=subprocess.DEVNULL, check=True)
        git("add", "--", *changes)
        git("diff", "--cached", "--check")
        git("commit", "-S", "-m", f"chore(release): prepare {tag}", "--", *changes)
    except BaseException:
        if git("rev-parse", "HEAD") == before:
            git("restore", "--staged", "--", *changes)
            for path, data in originals.items():
                Path(path).write_bytes(data)
        raise


def main():
    os.chdir(ROOT)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version", help="X.Y.Z or X.Y.Z-rc.N, without a leading v")
    parser.add_argument("--package", default="arca-rs", choices=sorted(MANIFESTS))
    parser.add_argument("--workspace", action="store_true", help="Bump all crates with the root SDK")
    operation = parser.add_mutually_exclusive_group()
    operation.add_argument("--tag-only", action="store_true", help="Tag an already versioned commit")
    operation.add_argument("--commit-only", action="store_true",
                           help="Prepare a signed version bump on a PR branch without tagging")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--dry-run", action="store_true", help="Preview only (default)")
    mode.add_argument("--execute", action="store_true", help="Sign the selected Git objects locally")
    parser.add_argument("--push", action="store_true", help="With --execute, push main and the tag atomically")
    args = parser.parse_args()
    if not re.fullmatch(VERSION, args.version):
        parser.error("expected SemVer without build metadata")
    if args.push and not args.execute:
        parser.error("--push requires --execute")
    if args.push and args.commit_only:
        parser.error("--commit-only leaves pushing the PR branch to the maintainer")
    if args.workspace and args.package != "arca-rs":
        parser.error("--workspace requires the root SDK")
    packages = list(MANIFESTS) if args.workspace else members(args.package)
    tag = prefix(args.package) + args.version
    if git("tag", "--list", tag):
        parser.error(f"{tag} already exists")
    if args.execute:
        branch = git("branch", "--show-current")
        if not branch or git("status", "--porcelain"):
            parser.error("execution requires a clean branch checkout")
        if args.commit_only and branch == "main":
            parser.error("--commit-only requires a PR branch")
        if not args.commit_only and branch != "main":
            parser.error("tag creation requires main")
        if git("config", "--get", "gpg.format") != "ssh":
            parser.error("configure Git SSH signing before release")
        if args.push and git("ls-remote", "--tags", "origin", f"refs/tags/{tag}"):
            parser.error(f"{tag} already exists on origin")

    print(f"Prepare {tag} at {git('rev-parse', '--short', 'HEAD')}")
    if args.tag_only:
        check_versions(packages, args.version)
    else:
        changes = prepare(packages, args.version, tag)
        if not changes:
            parser.error("nothing to update, use --tag-only")
        for path in changes:
            print(f"  {path}")
        if args.execute:
            commit(changes, tag, packages, args.version)
    if not args.execute:
        print("Dry run. Use --execute to sign locally.")
        return
    verify_signature("commit", "HEAD")
    if args.commit_only:
        print("Open a release PR. Once merged, update main and use --tag-only.")
        return
    git("tag", "-s", tag, "-m", f"Release {tag}")
    verify_signature("tag", f"refs/tags/{tag}")
    if args.push:
        git("push", "--no-follow-tags", "--atomic", "origin", "main", f"refs/tags/{tag}")
    else:
        if not args.tag_only:
            print("Push main with git push --no-follow-tags origin main, then wait for green CI.")
        print(f"After dependencies reach crates.io, run git push --no-follow-tags origin refs/tags/{tag}")


if __name__ == "__main__":
    main()
