#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Every todo!/unimplemented! in Rust sources must carry a ticket id: todo!("CE-NNN").
# Every TODO/FIXME comment must name a ticket too. Exits non-zero on violations.
set -euo pipefail
cd "$(dirname "$0")/../.."
status=0
# macro calls without a CE-NNN literal
bad=$(grep -rnE '\b(todo|unimplemented)!\s*\(' --include='*.rs' crates/ce-* | grep -vE '(todo|unimplemented)!\s*\(\s*"CE-[0-9]{3}"\s*\)' | grep -vE '^[^:]+:[0-9]+:\s*//' || true)
if [ -n "$bad" ]; then echo "todo!/unimplemented! without a CE-NNN ticket id:"; echo "$bad"; status=1; fi
bad=$(grep -rnE '(TODO|FIXME)' --include='*.rs' --include='*.py' --include='*.sh' crates/ce-* reference/confidential-engine scripts/confidential-engine | grep -v 'check-todos.sh' | grep -vE '(TODO|FIXME)[^A-Za-z0-9]*\(?CE-[0-9]{3}' || true)
if [ -n "$bad" ]; then echo "TODO/FIXME comment without a ticket id:"; echo "$bad"; status=1; fi
# every ticket id referenced in code must exist in TASKS.md
for id in $(grep -rhoE 'CE-[0-9]{3}' --include='*.rs' crates/ce-* | sort -u); do
  if ! grep -qE "^### $id\b" docs/confidential-engine/TASKS.md; then echo "ticket $id referenced in code but missing from docs/confidential-engine/TASKS.md"; status=1; fi
done
[ $status -eq 0 ] && echo "check-todos: ok"
exit $status
