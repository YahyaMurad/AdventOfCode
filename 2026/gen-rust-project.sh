#!/usr/bin/env bash
# Regenerates rust-project.json so rust-analyzer treats every Day*/solution.rs as a crate.
cd "$(dirname "$0")"
{
  echo '{'
  echo "  \"sysroot\": \"$(rustc --print sysroot)\","
  echo '  "crates": ['
  first=1
  for f in Day*/solution.rs; do
    [ $first -eq 1 ] || echo ','
    first=0
    printf '    { "root_module": "%s", "edition": "2024", "deps": [], "is_workspace_member": true }' "$f"
  done
  echo
  echo '  ]'
  echo '}'
} > rust-project.json
