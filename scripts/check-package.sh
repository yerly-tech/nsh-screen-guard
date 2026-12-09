#!/usr/bin/env bash
set -euo pipefail

root_directory="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_directory"

status_before="$(git status --short)"
temporary_directory="$(mktemp -d "${TMPDIR:-/tmp}/nsh-screen-guard-package.XXXXXX")"
cleanup() {
    chmod -R u+w "$temporary_directory"
    rm -r "$temporary_directory"
}
trap cleanup EXIT

cargo package --allow-dirty

crate_version="$(sed -n 's/^version = "\([^"]*\)"$/\1/p' Cargo.toml | head -n 1)"
if [[ -z "$crate_version" ]]; then
    printf 'error: could not read the crate version from Cargo.toml\n' >&2
    exit 1
fi

crate_name="nsh-screen-guard"
crate_archive="$root_directory/target/package/$crate_name-$crate_version.crate"
package_directory="$temporary_directory/$crate_name-$crate_version"
tar -xzf "$crate_archive" -C "$temporary_directory"

for required_file in nsh.json src/index.tsx; do
    if [[ ! -f "$package_directory/$required_file" ]]; then
        printf 'error: packaged crate is missing %s\n' "$required_file" >&2
        exit 1
    fi
done

for excluded_path in docs/notes examples tests/app .github; do
    if [[ -e "$package_directory/$excluded_path" || -L "$package_directory/$excluded_path" ]]; then
        printf 'error: packaged crate must not contain %s\n' "$excluded_path" >&2
        exit 1
    fi
done

app_directory="$temporary_directory/app"
mkdir "$app_directory"
tar -C "$root_directory/tests/app" --exclude='./.nsh' --exclude='./target' -cf - . \
    | tar -C "$app_directory" -xf -
rm "$app_directory/nsh.lock"
(
    cd "$app_directory"
    nsh add --path "$package_directory"
    nsh test
)

status_after="$(git status --short)"
if [[ "$status_before" != "$status_after" ]]; then
    printf 'error: package check changed the repository working tree\n' >&2
    exit 1
fi
