"""Keep the offline CLI catalog in sync with the reviewed SDK inventory."""
from pathlib import Path
import argparse

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--write", action="store_true", help="regenerate files before review")
    args = parser.parse_args()
    out = Path("tools/arca-rs-cli/catalog")
    for item in ["sources", "coverage", "services", "dispatch"]:
        if item == "dispatch":
            data = Path("tests/fixtures/dispatch.tsv").read_bytes()
            destination = out / "dispatch.tsv"
        else:
            lines = Path(f"docs/{item}.md").read_text(encoding="utf-8").splitlines()
            data = "".join(s + "\n" for s in lines if s.startswith(("| ", "## "))).encode()
            destination = out / f"{item}.txt"
        if args.write:
            destination.write_bytes(data)
        if data != destination.read_bytes():
            raise SystemExit(f"Stale {destination}. Run python3 .github/scripts/cli_catalog.py --write")

if __name__ == "__main__":
    main()
