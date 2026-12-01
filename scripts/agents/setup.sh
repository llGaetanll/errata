#!/bin/sh
set -eu

common=$(git rev-parse --path-format=absolute --git-common-dir)
root=$(dirname "$common")

resolver_hidden="data/raw data/real data/realism .harness/realism .harness/holdout crates/test-gen crates/test-realism configs/gen docs/generator.md agents/generator.md agents/journal/generator.md"
generator_hidden="data/real/test .harness/realism .harness/holdout crates/errata-core crates/errata-cli crates/test-harness configs/resolve docs/resolver.md agents/resolver.md agents/speed.md agents/journal/resolver.md agents/journal/speed.md"
shared_readonly="agents.toml real.toml crates/api-common crates/test-realism crates/util-csv crates/test-metrics crates/test-harness suite.toml scripts .githooks docs/architecture.md docs/harness.md docs/agents.md agents/resolver.md agents/speed.md agents/generator.md CLAUDE.md"

rules() {
    for path in $1; do
        printf '      "Read(//%s/%s)",\n      "Read(//%s/%s/**)",\n' "${root#/}" "$path" "${root#/}" "$path"
        for checkout in .harness/worktree .harness/generator .harness/land; do
            printf '      "Read(//%s/%s/%s)",\n      "Read(//%s/%s/%s/**)",\n' \
                "${root#/}" "$checkout" "$path" "${root#/}" "$checkout" "$path"
        done
    done
    for path in $2; do
        for tool in Edit; do
            printf '      "%s(/%s)",\n      "%s(/%s/**)",\n' "$tool" "$path" "$tool" "$path"
        done
    done
}

setup() {
    role=$1
    hidden=$2
    others=$3
    tree="$root/.agents/$role"

    if [ ! -d "$tree" ]; then
        git -C "$root" worktree add --quiet --detach "$tree" master
    fi
    git -C "$tree" sparse-checkout set --no-cone '/*' $(for path in $hidden; do printf '!/%s ' "$path"; done)
    git -C "$tree" checkout --quiet --detach master

    mkdir -p "$tree/.claude"
    {
        printf '{\n  "permissions": {\n    "allow": ["Bash", "Read", "Edit", "Write", "Glob", "Grep"],\n    "deny": [\n'
        rules "$hidden" "$shared_readonly"
        for other in $others; do
            printf '      "Read(//%s/.agents/%s/**)",\n' "${root#/}" "$other"
        done
        printf '      "Bash(git push:*)",\n      "Bash(git reset --hard:*)",\n      "Bash(git update-ref:*)"\n    ]\n  }\n}\n'
    } > "$tree/.claude/settings.local.json"
    echo "setup: $role at $tree"
}

setup resolver "$resolver_hidden" "speed generator"
setup speed "$resolver_hidden" "resolver generator"
setup generator "$generator_hidden" "resolver speed"
