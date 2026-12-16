"""Offline contracts for the local release helper and tag workflow."""

import json
import os
from pathlib import Path
import re
import subprocess
import tomllib
import unittest
from unittest.mock import patch

import release
import verify_release as gate


class ReleaseTests(unittest.TestCase):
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
        self.assertNotIn("site/index.html", edits)
        self.assertNotIn(release.CLI_SOURCE, edits)
        with patch.object(release, "changelog", return_value="## [9.8.7]"):
            root = release.prepare(release.members("arca-rs"), "9.8.7", "v9.8.7")
        self.assertIn('const SDK_REQUIREMENT: &str = "9.8.7";', root[release.CLI_SOURCE])
        for page in ("site/index.html", "site/en/index.html"):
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
