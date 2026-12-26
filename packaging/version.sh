#!/usr/bin/env bash
# Prints the version in the workspace's Cargo.toml.
set -euo pipefail

manifest=$(dirname "$0")/../Cargo.toml
sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"$/\1/p' "$manifest"
