import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib
import urllib.error
import urllib.request


DEPENDENCY_TABLES = re.compile(
    r"^(?:dependencies|dev-dependencies|build-dependencies|workspace\.dependencies"
    r"|target\..+\.(?:dependencies|dev-dependencies|build-dependencies))$"
)

CRATES_IO_API = "https://crates.io/api/v1/crates"
USER_AGENT = "fontspector-release-check (https://github.com/fonttools/fontspector)"

VERSION_RE = re.compile(
    r"^(?P<major>\d+)(?:\.(?P<minor>\d+))?(?:\.(?P<patch>\d+))?"
    r"(?:-(?P<pre>[0-9A-Za-z.-]+))?(?:\+[0-9A-Za-z.-]+)?$"
)
COMPARATOR_RE = re.compile(r"^(?P<op>[=^~<>]=?)?\s*(?P<spec>[0-9A-Za-z.*+-]+)$")


def _parse_version(text):
    match = VERSION_RE.match(text)
    if match is None:
        raise ValueError(f"unsupported version {text!r}")
    core = text.split("+", 1)[0].split("-", 1)[0]
    return (
        (
            int(match.group("major")),
            int(match.group("minor") or 0),
            int(match.group("patch") or 0),
        ),
        core.count(".") + 1,
        match.group("pre") or "",
    )


def _prerelease_key(prerelease):
    if not prerelease:
        return (1,)
    identifiers = [
        (0, int(identifier), "") if identifier.isdigit() else (1, 0, identifier)
        for identifier in prerelease.split(".")
    ]
    return (0, tuple(identifiers))


def _version_key(version):
    parts, _, prerelease = _parse_version(version)
    return parts, _prerelease_key(prerelease)


def _caret_upper(parts):
    major, minor, patch = parts
    if major:
        return (major + 1, 0, 0)
    if minor:
        return (0, minor + 1, 0)
    return (0, 0, patch + 1)


def _tilde_upper(parts, specified):
    major, minor, _ = parts
    if specified > 1:
        return (major, minor + 1, 0)
    return (major + 1, 0, 0)


def _matches_wildcard(version, spec):
    parts, _, prerelease = _parse_version(version)
    if prerelease:
        return False
    fields = spec.split(".")
    if fields[0] == "*":
        return True
    if parts[0] != int(fields[0]):
        return False
    return len(fields) == 1 or fields[1] == "*" or parts[1] == int(fields[1])


def satisfies(version, requirement):
    """Return whether a local version meets a cargo version requirement."""
    for comparator in requirement.split(","):
        comparator = comparator.strip()
        if comparator == "*":
            continue
        match = COMPARATOR_RE.match(comparator)
        if match is None:
            raise ValueError(f"unsupported version requirement {requirement!r}")
        operator = match.group("op") or "^"
        spec = match.group("spec")
        if "*" in spec:
            if operator != "^" or not _matches_wildcard(version, spec):
                return False
            continue
        target_parts, specified, target_prerelease = _parse_version(spec)
        version_parts, _, version_prerelease = _parse_version(version)
        # A pre-release only matches a requirement that names one.
        if version_prerelease and not target_prerelease:
            return False
        key = _version_key(version)
        target = _version_key(spec)
        if operator == "=" and key != target:
            return False
        if operator == ">" and key <= target:
            return False
        if operator == ">=" and key < target:
            return False
        if operator == "<" and key >= target:
            return False
        if operator == "<=" and key > target:
            return False
        if operator == "^" and (
            key < target or version_parts >= _caret_upper(target_parts)
        ):
            return False
        if operator == "~" and (
            key < target or version_parts >= _tilde_upper(target_parts, specified)
        ):
            return False
    return True


def load_metadata():
    result = subprocess.run(
        ["cargo", "metadata", "--format-version=1"],
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        print(
            result.stderr.strip()
            or "cargo metadata failed; check the workspace manifests",
            file=sys.stderr,
        )
        raise SystemExit(1)
    return json.loads(result.stdout)


def workspace_packages(metadata):
    root = Path(metadata["workspace_root"]).resolve()
    return [
        pkg
        for pkg in metadata["packages"]
        if Path(pkg["manifest_path"]).resolve().is_relative_to(root)
    ]


def dependency_signature(dependencies):
    """Consumer-visible dependencies, normalised for comparison."""
    signature = set()
    for dependency in dependencies:
        kind = dependency.get("kind") or "normal"
        if kind == "dev":
            continue
        signature.add(
            (
                dependency["name"],
                dependency["req"],
                kind,
                bool(dependency.get("optional", False)),
                bool(dependency.get("uses_default_features", True)),
                tuple(sorted(dependency.get("features") or [])),
                dependency.get("target"),
            )
        )
    return signature


def registry_dependencies(name, version):
    """Dependency signature of a published crate, or None if unpublished."""
    url = f"{CRATES_IO_API}/{name}/{version}/dependencies"
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            payload = json.load(response)
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return None
        raise RuntimeError(
            f"could not query crates.io for {name} {version}: {error}"
        ) from error
    except urllib.error.URLError as error:
        raise RuntimeError(
            f"could not query crates.io for {name} {version}: {error}"
        ) from error
    return dependency_signature(
        {
            "name": dependency["crate_id"],
            "req": dependency["req"],
            "kind": dependency["kind"],
            "optional": dependency["optional"],
            "uses_default_features": dependency["default_features"],
            "features": dependency["features"],
            "target": dependency["target"],
        }
        for dependency in payload["dependencies"]
    )


def published_drift(metadata):
    """Published crates whose dependency set no longer matches the manifest.

    A workspace dependency change (for example a crate that all profiles
    inherit) rewrites the manifest every crate would publish, without touching
    the crate's own files. smart-release judges changes per crate directory, so
    it will not republish those crates; the stale versions on crates.io then
    pull old dependencies into the tarballs that are verified at publish time.
    """
    drift = []
    for package in workspace_packages(metadata):
        if package["publish"] == []:
            continue
        published = registry_dependencies(package["name"], package["version"])
        if published is None:
            continue
        local = dependency_signature(package["dependencies"])
        if local != published:
            drift.append(
                {
                    "package": package["name"],
                    "version": package["version"],
                    "added": local - published,
                    "removed": published - local,
                }
            )
    return drift


def describe_drift(entry):
    added = {item[0]: item for item in entry["added"]}
    removed = {item[0]: item for item in entry["removed"]}
    changes = []
    for name in sorted(set(added) | set(removed)):
        before = removed.get(name)
        after = added.get(name)
        if before and after and before[1] != after[1]:
            changes.append(f"{name} {before[1]} -> {after[1]}")
        elif after:
            changes.append(f"{name} {after[1]} added")
        else:
            changes.append(f"{name} {before[1]} removed")
    return ", ".join(changes)


def bump_published_versions(drift):
    """Give each drifting crate a new version so it gets republished."""
    for entry in drift:
        print(
            f"Bumping {entry['package']} {entry['version']} for republication",
            file=sys.stderr,
        )
        result = subprocess.run(
            ["cargo", "set-version", "--bump", "patch", "-p", entry["package"]],
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            check=False,
        )
        print(result.stdout, end="", file=sys.stderr)
        if result.returncode != 0:
            raise RuntimeError(f"could not bump {entry['package']}")


def repair(metadata):
    """Fix dependency requirements and return refreshed metadata."""
    root = Path(metadata["workspace_root"]).resolve()
    issues = dependency_issues(metadata)
    if issues:
        upgrade_requirements(root, issues)
        metadata = load_metadata()
        issues = dependency_issues(metadata)
        add_missing_versions(root, issues)
        metadata = load_metadata()
    return metadata


def dependency_issues(metadata):
    root = Path(metadata["workspace_root"]).resolve()
    packages = workspace_packages(metadata)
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
                            "kind": "no-metadata",
                            "path": path,
                        }
                    )
                continue
            version = target["version"]
            requirement = dependency["req"]
            if requirement == "*":
                kind = "missing"
            elif not satisfies(version, requirement):
                kind = "incompatible"
            elif requirement not in {
                f"^{version}",
                f"~{version}",
                f"={version}",
                f">={version}",
            }:
                kind = "stale"
            else:
                continue
            issues.append(
                {
                    "package": package["name"],
                    "key": key,
                    "dependency": dependency["name"],
                    "version": version,
                    "requirement": requirement,
                    "kind": kind,
                    "manifest": package["manifest_path"],
                }
            )
    return issues


def describe(issue):
    if issue["kind"] == "no-metadata":
        return (
            f'{issue["package"]}: dependency {issue["key"]} has no package metadata '
            f'at {issue["path"]}'
        )
    if issue["kind"] == "missing":
        return (
            f'{issue["package"]}: dependency {issue["key"]} has no explicit version '
            f'(expected {issue["version"]})'
        )
    if issue["kind"] == "incompatible":
        return (
            f'{issue["package"]}: dependency {issue["key"]} requires '
            f'{issue["requirement"]}, which does not match local version '
            f'{issue["version"]}'
        )
    return (
        f'{issue["package"]}: dependency {issue["key"]} requires '
        f'{issue["requirement"]}, but local version is {issue["version"]}'
    )


def upgrade_requirements(root, issues):
    """Point each stale or incompatible requirement at the local crate."""
    upgrades = {
        (issue["dependency"], issue["version"])
        for issue in issues
        if issue["version"] is not None and issue["kind"] != "missing"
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
        if issue["kind"] != "missing":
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
    """Order publishable crates so that dependencies come before dependants."""
    packages = {pkg["id"]: pkg for pkg in metadata["packages"]}
    publishable = {
        member
        for member in metadata["workspace_members"]
        if packages[member]["publish"] != []
    }
    dependencies = {}
    for node in (metadata.get("resolve") or {}).get("nodes", []):
        dependencies[node["id"]] = {
            dependency["pkg"]
            for dependency in node["deps"]
            if dependency["pkg"] in publishable
            and any(
                kind.get("kind") != "dev"
                for kind in dependency.get("dep_kinds") or [{}]
            )
        }

    def name(package_id):
        return packages[package_id]["name"]

    # Visit the umbrella crate last so the release ends on it. This cannot
    # reorder a real dependency: if anything depended on it, visiting that
    # crate would pull fontspector in first.
    roots = sorted(publishable, key=lambda p: (name(p) == "fontspector", name(p)))

    order = []
    visited = set()
    stack = []

    def visit(package_id):
        if package_id in visited:
            return
        if package_id in stack:
            cycle = stack[stack.index(package_id) :] + [package_id]
            raise RuntimeError(
                "dependency cycle between publishable crates: "
                + " -> ".join(name(p) for p in cycle)
            )
        stack.append(package_id)
        for dependency in sorted(dependencies.get(package_id, ()), key=name):
            visit(dependency)
        stack.pop()
        visited.add(package_id)
        order.append(name(package_id))

    for package_id in roots:
        visit(package_id)
    return order


def warn(message):
    """Emit a warning, as an annotation when running on GitHub Actions."""
    if os.environ.get("GITHUB_ACTIONS") == "true":
        print(f"::warning::{message}", file=sys.stderr)
    else:
        print(f"warning: {message}", file=sys.stderr)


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
    parser.add_argument(
        "--published",
        action="store_true",
        help="also compare each crate with the dependency set published on "
        "crates.io, which catches crates that must be republished",
    )
    args = parser.parse_args()

    metadata = load_metadata()
    if args.fix:
        metadata = repair(metadata)

    if args.published:
        try:
            drift = published_drift(metadata)
            # Bumping one crate changes its dependants' requirements, so keep
            # going until no crate needs republishing.
            for _ in range(50):
                if not drift or not args.fix:
                    break
                bump_published_versions(drift)
                metadata = repair(load_metadata())
                drift = published_drift(metadata)
            else:
                print("gave up waiting for versions to converge", file=sys.stderr)
                return 1
        except RuntimeError as error:
            print(error, file=sys.stderr)
            return 1
        for entry in drift:
            print(
                f"{entry['package']} {entry['version']} is published with a "
                f"different dependency set and must be republished: "
                f"{describe_drift(entry)}",
                file=sys.stderr,
            )
        if drift:
            return 1

    issues = dependency_issues(metadata)
    if issues:
        for issue in issues:
            if issue["kind"] == "stale":
                warn(f"{describe(issue)} (run with --fix to tighten)")
                continue
            print(describe(issue), file=sys.stderr)
        if any(issue["kind"] != "stale" for issue in issues):
            return 1

    try:
        order = publishable_crates(metadata)
    except RuntimeError as error:
        print(error, file=sys.stderr)
        return 1
    print(" ".join(order))
    return 0


if __name__ == "__main__":
    sys.exit(main())
