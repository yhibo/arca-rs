"""Offline contracts for the local release helper and tag workflow."""

import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib
import unittest
from unittest.mock import Mock, call, patch

import release
import verify_release as gate


class ReleaseTests(unittest.TestCase):
    def test_ssh_checks_stay_offline_and_never_fall_back(self):
        obj = "tree tree\ngpgsig -----BEGIN SSH SIGNATURE-----\n\nmessage"
        with patch.object(release, "github") as api, patch.object(release, "git") as git:
            git.side_effect = [obj, "", obj, subprocess.CalledProcessError(1, "git")]
            release.verify_signature("commit", "HEAD")
            self.assertEqual(git.call_args.args[-2:], ("verify-commit", "HEAD"))
            with self.assertRaises(subprocess.CalledProcessError):
                release.verify_signature("commit", "HEAD")
            git.side_effect = ["tag\n-----BEGIN PGP SIGNATURE-----\n-----END PGP SIGNATURE-----"]
            with self.assertRaises(SystemExit):
                release.verify_signature("tag", "refs/tags/v1.2.3")
            api.assert_not_called()

    def test_github_squash_requires_exact_verified_commit_and_merged_pr(self):
        sha = "a" * 40
        path = f"repos/{release.REPOSITORY}/commits/{sha}"
        signature = "-----BEGIN PGP SIGNATURE-----\n\nexample\n-----END PGP SIGNATURE-----"
        header = "tree tree\ngpgsig " + signature.replace("\n", "\n ")
        user = {"id": release.MAINTAINER_ID, "login": "yhibo"}
        repo = {"id": release.REPOSITORY_ID, "full_name": release.REPOSITORY}
        proof = {"verified": True, "reason": "valid", "signature": signature + "\n"}
        record = {
            "sha": sha, "url": "https://api.github.com/" + path, "author": user, "parents": [{}],
            "committer": {"id": release.WEB_FLOW_ID, "login": "web-flow"},
            "commit": {"committer": {"name": "GitHub", "email": "noreply@github.com"},
                       "verification": proof},
        }
        pr = {"state": "closed", "merged_at": "2026-01-01T00:00:00Z", "merge_commit_sha": sha,
              "base": {"ref": "main", "repo": repo}, "user": user.copy()}
        with patch.object(release, "git", side_effect=[header + "\n\nmessage", sha]), \
                patch.object(release, "github", side_effect=[record, [pr]]) as api:
            release.verify_signature("commit", "HEAD")
            self.assertEqual(api.call_args_list, [call(path + "?per_page=1"), call(path + "/pulls")])
        for field, change in [
            (record, {"sha": "b" * 40}), (record, {"url": "wrong"}), (record, {"parents": [{}, {}]}),
            (record["committer"], {"login": "other"}), (record["committer"], {"id": 0}),
            (record["commit"]["committer"], {"name": "other"}), (user, {"id": 0}),
            (user, {"login": "other"}), (proof, {"verified": False}), (proof, {"reason": "invalid"}),
            (proof, {"signature": signature.replace("example", "different")}),
            (pr, {"merged_at": None}), (pr, {"merge_commit_sha": "b" * 40}),
            (pr["base"], {"ref": "other"}), (repo, {"full_name": "fork/arca-rs"}),
            (repo, {"id": 0}), (pr["user"], {"login": "other"}),
        ]:
            with self.subTest(change=change), patch.dict(field, change), \
                    patch.object(release, "github", side_effect=[record, [pr]]):
                with self.assertRaises(SystemExit):
                    release.verify_github_commit(sha, header)
        with patch.object(release, "github", side_effect=[record, []]), self.assertRaises(SystemExit):
            release.verify_github_commit(sha, header)
        with patch.object(release, "github", side_effect=OSError), self.assertRaises(SystemExit):
            release.verify_github_commit(sha, header)

    def test_github_transport_is_public_locally_and_uses_gh_in_actions(self):
        path = "repos/yhibo/arca-rs/commits/" + "a" * 40
        response = io.BytesIO(b"{}")
        response.geturl = Mock(return_value="https://api.github.com/" + path)
        with patch.dict(os.environ, {"GITHUB_ACTIONS": "false"}), \
                patch.object(release, "urlopen", return_value=response) as request:
            self.assertEqual(release.github(path), {})
            self.assertFalse(request.call_args.args[0].has_header("Authorization"))
        with patch.dict(os.environ, {"GITHUB_ACTIONS": "true", "GITHUB_REPOSITORY": release.REPOSITORY}), \
                patch.object(subprocess, "check_output", return_value=b"{}") as gh:
            self.assertEqual(release.github(path), {})
            gh.assert_called_once_with(["gh", "api", "--hostname", "github.com", path])
            os.environ["GITHUB_REPOSITORY"] = "fork/arca-rs"
            with self.assertRaises(SystemExit):
                release.github(path)

    def test_pr_preparation_signs_only_the_commit(self):
        with patch.object(sys, "argv", ["release.py", "9.8.7", "--commit-only", "--execute"]), \
                patch.object(release, "git", side_effect=["", "release/test", "", "ssh", "abcd"]), \
                patch.object(release, "prepare", return_value={"Cargo.toml": "test"}), \
                patch.object(release, "commit") as commit, patch.object(release, "verify_signature") as verify:
            release.main()
            commit.assert_called_once()
            verify.assert_called_once_with("commit", "HEAD")

    def test_every_workspace_member_has_a_publishable_manifest(self):
        patterns = tomllib.loads(release.read("Cargo.toml"))["workspace"]["members"]
        manifests = {"Cargo.toml"} | {
            str(path) for pattern in patterns for path in Path(".").glob(pattern + "/Cargo.toml")
        }
        self.assertEqual(set(release.MANIFESTS.values()), manifests)
        for name, path in release.MANIFESTS.items():
            with self.subTest(package=name):
                package = tomllib.loads(release.read(path))["package"]
                self.assertEqual(package["name"], name)
                self.assertEqual(package["publish"], ["crates-io"])
                self.assertEqual(package["license"], "MIT OR Apache-2.0")

    def test_version_grammar(self):
        for good in ("0.1.0", "1.0.0-rc.1", "2.10.0-alpha.0"):
            self.assertRegex(good, "^" + release.VERSION + "$")
        for bad in ("v1.2.3", "1.2", "1.02.3", "1.2.3-rc.01", "1.2.3-", "1.2.3+x"):
            self.assertIsNone(re.fullmatch(release.VERSION, bad))

    def test_version_plan(self):
        version = "9.8.7-rc.1"
        with patch.object(release, "changelog", return_value="## [9.8.7-rc.1]"):
            edits = release.prepare(list(release.MANIFESTS), version, "v" + version)
        for name, path in release.MANIFESTS.items():
            manifest = tomllib.loads(edits[path])
            self.assertEqual(manifest["package"]["version"], version)
            self.assertEqual(release.lock_version(edits["Cargo.lock"], name, version), edits["Cargo.lock"])
            for package, dep in manifest.get("dependencies", {}).items():
                if package in release.MANIFESTS and "version" in dep:
                    self.assertEqual(dep["version"], version)
        pages = ("site/index.html", "site/en/index.html", "site/cli/index.html", "site/en/cli/index.html")
        for page in pages:
            self.assertNotIn(page, edits)
        self.assertNotIn(release.CLI_SOURCE, edits)
        with patch.object(release, "changelog", return_value="## [9.8.7]"):
            root = release.prepare(release.members("arca-rs"), "9.8.7", "v9.8.7")
        self.assertIn('const SDK_REQUIREMENT: &str = "9.8.7";', root[release.CLI_SOURCE])
        for page in pages:
            self.assertIn('"version": "9.8.7"', root[page])
            self.assertIn("/releases/tag/v9.8.7", root[page])
        sibling = release.prepare(["arca-rs-documents"], version, "arca-rs-documents-v" + version)
        self.assertIn(version, sibling["Cargo.toml"])
        self.assertNotIn("CHANGELOG.md", sibling)

    def test_cli_patch_does_not_bump_the_sdk(self):
        package = "arca-rs-cli"
        manifest = release.MANIFESTS[package]
        edits = release.prepare(release.members(package), "9.8.7", "arca-rs-cli-v9.8.7")
        self.assertEqual(set(edits), {manifest, "Cargo.lock"})
        cli = tomllib.loads(edits[manifest])
        self.assertEqual(cli["package"]["version"], "9.8.7")
        self.assertEqual(cli["dependencies"], tomllib.loads(release.read(manifest))["dependencies"])

    def test_cli_tag_checks_both_signatures_and_only_the_cli_version(self):
        tag = "arca-rs-cli-v9.8.7"
        head = "a" * 40
        header = f"object {head}\ntype commit\ntag {tag}\n"
        with patch.object(gate, "git", side_effect=[head, head, "", header]), \
                patch.object(gate, "verify_signature") as verify, \
                patch.object(gate, "check_versions") as check:
            self.assertEqual(gate.verify_tag(tag, head), ("arca-rs-cli", "9.8.7", head))
            verify.assert_any_call("tag", "refs/tags/" + tag)
            verify.assert_any_call("commit", head)
            check.assert_called_once_with(["arca-rs-cli"], "9.8.7")
        for bad in ("arca-rs-cli-9.8.7", "arca-rs-cli-v9.8", "arca-rs-unknown-v9.8.7"):
            with self.assertRaises(SystemExit):
                gate.verify_tag(bad, head)

    def test_stale_cli_requirement_blocks_a_stable_tag(self):
        package = "arca-rs-cli"
        original = release.read
        version = tomllib.loads(original(release.MANIFESTS[package]))["package"]["version"]
        release.check_versions([package], version)

        def stale(path):
            if path == release.CLI_SOURCE:
                return 'const SDK_REQUIREMENT: &str = "0.0.0";'
            return original(path)

        with patch.object(release, "read", side_effect=stale):
            with self.assertRaisesRegex(SystemExit, "SDK dependency"):
                release.check_versions([package], version)

    def test_registry_policy(self):
        with patch.object(gate, "registered") as registered:
            self.assertEqual(gate.publication("arca-rs", "1.2.3-rc.1"), "prerelease")
            registered.assert_not_called()
            with patch.object(gate, "read", return_value='[package]\npublish = false'):
                self.assertEqual(gate.publication("arca-rs", "1.2.3"), "disabled")
                registered.assert_not_called()
            with patch.object(gate, "read", return_value='[package]\nlicense = "MIT"'):
                registered.side_effect = [False, True, False, True, True]
                for expected in ("bootstrap", "publish", "published"):
                    self.assertEqual(gate.publication("arca-rs", "1.2.3"), expected)
            registered.side_effect = [False, True, False, True, True]
            for expected in ("bootstrap", "publish", "published"):
                self.assertEqual(gate.publication("arca-rs-cli", "1.2.3"), expected)

    def test_waits_for_main_and_rejects_failed_ci(self):
        sha = "a" * 40

        def response(conclusion):
            return json.dumps({"workflow_runs": [
                {"head_sha": sha, "status": "completed", "conclusion": conclusion, "html_url": "local"}
            ]})

        with patch.object(gate, "WORKFLOWS", ["check.yml"]), patch("time.sleep") as sleep:
            with patch.object(subprocess, "check_output", side_effect=[
                '{"workflow_runs": []}', response("success")
            ]) as api:
                gate.require_green("example/project", sha)
                sleep.assert_called_once()
                self.assertIn("branch=main&event=push&head_sha=" + sha, api.call_args.args[0][-1])
            with patch.object(subprocess, "check_output", return_value=response("failure")):
                with self.assertRaises(SystemExit):
                    gate.require_green("example/project", sha)


if __name__ == "__main__":
    os.chdir(release.ROOT)
    unittest.main()
