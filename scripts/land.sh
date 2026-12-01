#!/bin/sh
set -eu

common=$(git rev-parse --path-format=absolute --git-common-dir)
root=$(dirname "$common")
full="$root/.harness/land"
export CARGO_TARGET_DIR="$root/.harness/land-target"

git checkout --quiet -- Cargo.lock
git diff --quiet && git diff --cached --quiet || {
    echo "land: commit or discard your changes first" >&2
    exit 1
}
base=$(git rev-parse master)
if [ "$(git rev-list --count "master..HEAD")" = 0 ]; then
    echo "land: nothing to land" >&2
    exit 1
fi

if ! git rebase --quiet master; then
    conflicted=$(git diff --name-only --diff-filter=U)
    if [ "$conflicted" = "Cargo.lock" ]; then
        git checkout --ours Cargo.lock
        git add Cargo.lock
        GIT_EDITOR=true git rebase --continue
    else
        git rebase --abort
        echo "land: rebase onto master conflicts in: $conflicted" >&2
        exit 1
    fi
fi

checkout_full() {
    git -C "$root" worktree prune
    if [ -d "$full" ]; then
        git -C "$full" checkout --quiet --detach --force "$1"
        git -C "$full" clean -fdxq
    else
        git -C "$root" worktree add --quiet --detach "$full" "$1"
    fi
}

checkout_full HEAD
(cd "$full" && cargo metadata --format-version 1 >/dev/null)
if ! git -C "$full" diff --quiet -- Cargo.lock; then
    cp "$full/Cargo.lock" Cargo.lock
    git add Cargo.lock
    git commit --quiet --amend --no-edit --no-verify
    checkout_full HEAD
fi
(cd "$full" && cargo metadata --locked --format-version 1 >/dev/null) || {
    echo "land: Cargo.lock in the commit is stale after the repair" >&2
    exit 1
}

(
    cd "$full"
    cargo +nightly fmt --all --check || {
        echo "land: run cargo +nightly fmt --all and amend" >&2
        exit 1
    }
    cargo clippy --all-targets -q -- -D warnings
    cargo test -q >/dev/null
)

git update-ref refs/heads/master HEAD "$base"
echo "land: master is now $(git rev-parse --short HEAD), landed $(git rev-list --count "$base..HEAD") commit(s)"
