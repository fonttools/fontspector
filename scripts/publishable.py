import argparse
import json
from pathlib import Path
import re
import subprocess
import sys
import tomllib


DEPENDENCY_TABLES = re.compile(
    r"^(?:dependencies|dev-dependencies|build-dependencies|workspace\.dependencies"
    r"|target\..+\.(?:dependencies|dev-dependencies|build-dependencies))$"
)


def load_metadata():
    result = subprocess.run(
        ["cargo", "metadata", "--format-version=1"],
        stdout=subprocess.PIPE,
        text=True,
        check=True,
    )
    return json.loads(result.stdout)


def dependency_issues(metadata):
    root = Path(metadata["workspace_root"]).resolve()
    packages = [
        pkg
        for pkg in metadata["packages"]
        if Path(pkg["manifest_path"]).resolve().is_relative_to(root)
    ]
    packages_by_path = {
        Path(pkg["manifest_path"]).resolve().parent: pkg for pkg in packages
    }
    packages_by_name = {pkg["name"]: pkg for pkg in packages}
    issues = []
    for package in packages:
        # Never-published crates such as fontspector-web are built from the
        # workspace only, so their dependency requirements are not published.
        if package["publish"] == []:
            continue
        for dependency in package["dependencies"]:
            key = dependency["rename"] or dependency["name"]
            path = dependency.get("path")
            if path:
                path = Path(path).resolve()
                if not path.is_relative_to(root):
                    continue
                target = packages_by_path.get(path)
            else:
                target = packages_by_name.get(dependency["name"])
            if target is None:
                if path is not None:
                    issues.append(
                        {
                            "package": package["name"],
                            "key": key,
                            "dependency": dependency["name"],
                            "version": None,
                            "requirement": dependency["req"],
                            "path": path,
                        }
                    )
                continue
            version = target["version"]
            requirement = dependency["req"]
            if requirement in {
                f"^{version}",
                f"~{version}",
                f"={version}",
                f">={version}",
            }:
                continue
            issues.append(
                {
                    "package": package["name"],
                    "key": key,
                    "dependency": dependency["name"],
                    "version": version,
                    "requirement": requirement,
                    "manifest": package["manifest_path"],
                }
            )
    return issues


def describe(issue):
    if issue["version"] is None:
        return (
            f'{issue["package"]}: dependency {issue["key"]} has no package metadata '
            f'at {issue["path"]}'
        )
    if issue["requirement"] == "*":
        return (
            f'{issue["package"]}: dependency {issue["key"]} has no explicit version '
            f'(expected {issue["version"]})'
        )
    return (
        f'{issue["package"]}: dependency {issue["key"]} requires '
        f'{issue["requirement"]}, but {issue["dependency"]} is {issue["version"]}'
    )


def upgrade_requirements(root, issues):
    """Point each stale requirement at the version of the local crate."""
    upgrades = {
        (issue["dependency"], issue["version"])
        for issue in issues
        if issue["version"] is not None and issue["requirement"] != "*"
    }
    for name, version in sorted(upgrades):
        print(f"Upgrading {name} dependency to {version}", file=sys.stderr)
        result = subprocess.run(
            [
                "cargo",
                "upgrade",
                "--manifest-path",
                str(root / "Cargo.toml"),
                "--pinned",
                "allow",
                "-p",
                f"{name}@{version}",
            ],
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            check=False,
        )
        # Keep stdout for the crate list the release workflow consumes.
        print(result.stdout, end="", file=sys.stderr)
        if result.returncode != 0:
            print(f"cargo upgrade failed for {name}", file=sys.stderr)


def _dependency_key(key):
    escaped = re.escape(key)
    return rf'(?:"{escaped}"|\'{escaped}\'|{escaped})'


def _insert_version(manifest_path, key, version):
    """Add a version requirement to an existing path dependency."""
    path = Path(manifest_path)
    if not path.is_file():
        return False
    lines = path.read_text().splitlines(keepends=True)
    entry = re.compile(rf"^\s*{_dependency_key(key)}\s*=\s*\{{")
    section = None
    for index, line in enumerate(lines):
        stripped = line.strip()
        if stripped.startswith("[") and stripped.endswith("]"):
            section = stripped[1:-1]
            if section in {
                f"dependencies.{key}",
                f"dev-dependencies.{key}",
                f"build-dependencies.{key}",
                f"workspace.dependencies.{key}",
            }:
                for following in lines[index + 1 :]:
                    following = following.strip()
                    if following.startswith("["):
                        break
                    if re.match(r"^version\s*=", following):
                        return False
                lines.insert(index + 1, f'version = "{version}"\n')
                break
            continue
        if section is None or not DEPENDENCY_TABLES.match(section):
            continue
        if not entry.match(line):
            continue
        # Find the end of the inline table to inspect the whole entry.
        end = index
        depth = 0
        while end < len(lines):
            depth += lines[end].count("{") - lines[end].count("}")
            if depth <= 0:
                break
            end += 1
        block = "".join(lines[index : end + 1])
        # Inherited dependencies get their version from the workspace manifest.
        if re.search(r"\bworkspace\s*=", block) or re.search(r"\bversion\s*=", block):
            return False
        brace = line.index("{")
        lines[index] = f'{line[: brace + 1]} version = "{version}",{line[brace + 1:]}'
        break
    else:
        return False
    text = "".join(lines)
    try:
        tomllib.loads(text)  # Never write a manifest we broke.
    except tomllib.TOMLDecodeError:
        return False
    path.write_text(text)
    return True


def add_missing_versions(root, issues):
    """Give path dependencies without a version requirement one.

    `cargo upgrade` will not add a version where none exists, so this falls
    back to a narrow manifest edit; the caller re-checks the result.
    """
    added = 0
    for issue in issues:
        if issue["version"] is None or issue["requirement"] != "*":
            continue
        if _insert_version(
            Path(issue["manifest"]), issue["key"], issue["version"]
        ) or _insert_version(root / "Cargo.toml", issue["key"], issue["version"]):
            added += 1
            print(
                f"Added version {issue['version']} to {issue['package']} "
                f"dependency {issue['key']}",
                file=sys.stderr,
            )
    return added


def publishable_crates(metadata):
    packages = {pkg["id"]: pkg for pkg in metadata["packages"]}
    publishable = [
        packages[member]["name"]
        for member in metadata["workspace_members"]
        if packages[member]["publish"] != []
    ]
    # Move fontspector to end and check-api to start.
    if "fontspector" in publishable:
        publishable.remove("fontspector")
        publishable.append("fontspector")
    publishable.remove("fontspector-checkapi")
    publishable.insert(0, "fontspector-checkapi")
    return publishable


def main():
    parser = argparse.ArgumentParser(
        description="Check workspace crates pin each other to the right versions, "
        "and print the publishable crates in release order.",
    )
    parser.add_argument(
        "--fix",
        action="store_true",
        help="use `cargo upgrade` to correct inconsistent version requirements",
    )
    args = parser.parse_args()

    metadata = load_metadata()
    issues = dependency_issues(metadata)
    if issues and args.fix:
        root = Path(metadata["workspace_root"]).resolve()
        upgrade_requirements(root, issues)
        metadata = load_metadata()
        issues = dependency_issues(metadata)
        add_missing_versions(root, issues)
        metadata = load_metadata()
        issues = dependency_issues(metadata)
    if issues:
        for issue in issues:
            print(describe(issue), file=sys.stderr)
        return 1

    print(" ".join(publishable_crates(metadata)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
