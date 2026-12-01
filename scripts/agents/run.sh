#!/bin/sh
set -u

common=$(git rev-parse --path-format=absolute --git-common-dir)
root=$(dirname "$common")
controller="$root/.harness/controller"
harness="$root/.harness/controller-target/release/test-harness"
stop="$root/.agents/STOP"
log="$root/.agents/controller.log"
turn_timeout=${TURN_TIMEOUT:-3600}
agent=${AGENT_CMD:-claude}
max_failures=${MAX_FAILURES:-2}

say() {
    printf '%s %s\n' "$(date -Iseconds)" "$*" | tee -a "$log"
}

checkout() {
    git -C "$root" worktree prune
    if [ -d "$1" ]; then
        git -C "$1" checkout --quiet --detach --force "$2"
        git -C "$1" clean -fdq
    else
        git -C "$root" worktree add --quiet --detach "$1" "$2"
    fi
}

measure() {
    [ -f "$root/results/$1.json" ] && return 0
    "$harness" run --sha "$1" >>"$log" 2>&1
}

finish() {
    if [ "$detached" = 1 ] && ! git -C "$root" checkout --quiet master; then
        say "could not reattach the main checkout to master, run git checkout master there"
    fi
    say "controller stopped"
}

revert() {
    checkout "$controller" "$2"
    git -C "$controller" revert --no-commit "$1..$2"
    git -C "$controller" commit --quiet --no-verify -m "Revert $3 turn

The controller judged: $4

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
    git -C "$root" update-ref refs/heads/master "$(git -C "$controller" rev-parse HEAD)" "$2"
    say "reverted to $(git -C "$root" rev-parse --short master)"
    measure "$(git -C "$root" rev-parse master)"
}

pin() {
    decision=$("$harness" pin --sha "$1") || {
        say "checking the pin failed"
        return
    }
    say "pin: $decision"
    case $decision in
    move*) ;;
    *) return ;;
    esac
    tag=$(printf '%s' "$decision" | cut -d' ' -f2)
    git -C "$root" tag -a "$tag" "$1" -m "Generator release $tag

$decision"
    checkout "$controller" "$1"
    sed -i "s/^generator = .*/generator = \"$tag\"/" "$controller/suite.toml"
    git -C "$controller" commit --quiet --no-verify -am "Pin generator $tag

The controller judged: $decision

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
    git -C "$root" update-ref refs/heads/master "$(git -C "$controller" rev-parse HEAD)" "$1"
    say "pinned $tag at $(git -C "$root" rev-parse --short master)"
    old=$(git -C "$root" show "$1:suite.toml" | sed -n 's/^generator = "\(.*\)"/\1/p')
    [ -n "$old" ] && [ "$old" != "$tag" ] && rm -rf "$root/.harness/datasets/$old"
    measure "$(git -C "$root" rev-parse master)"
}

mkdir -p "$root/.agents" "$root/results"
rm -f "$stop"
checkout "$controller" master
say "building the controller's harness"
CARGO_TARGET_DIR="$root/.harness/controller-target" \
    cargo build --release --quiet --manifest-path "$controller/Cargo.toml" -p test-harness || exit 1

detached=0
if [ "$(git -C "$root" symbolic-ref -q HEAD)" = "refs/heads/master" ]; then
    git -C "$root" checkout --quiet --detach
    detached=1
fi
trap finish EXIT
trap 'exit 130' INT TERM

stalls=0
failures=0
while [ ! -e "$stop" ]; do
    before=$(git -C "$root" rev-parse master)
    if ! measure "$before"; then
        say "measuring $before failed, stopping"
        break
    fi
    duty=$("$harness" duty --sha "$before" --generator-stalls "$stalls")
    role=${duty%% *}
    reason=${duty#* }
    say "turn: $role on duty because $reason"

    tree="$root/.agents/$role"
    checkout "$tree" master
    prompt="You are the $role agent. The controller put you on duty because $reason. Read agents/$role.md and do exactly one iteration as it describes, then stop."
    if (cd "$tree" && ERRATA_AGENT=$role timeout "$turn_timeout" "$agent" -p "$prompt" --permission-mode acceptEdits >>"$log" 2>&1); then
        failures=0
    else
        failures=$((failures + 1))
        say "the $role agent failed ($failures in a row)"
        if [ "$failures" -ge "$max_failures" ]; then
            say "stopping after $failures failed turns, likely out of tokens"
            break
        fi
    fi

    after=$(git -C "$root" rev-parse master)
    if [ "$after" = "$before" ]; then
        say "nothing landed"
        verdict=none
    else
        if ! measure "$after"; then
            say "measuring $after failed"
        fi
        verdict=$("$harness" judge --before "$before" --after "$after" --role "$role")
        say "verdict: $verdict"
        case $verdict in
        revert*) revert "$before" "$after" "$role" "${verdict#revert }" ;;
        keep*) if [ "$role" = generator ]; then pin "$after"; fi ;;
        esac
    fi
    case $role:$verdict in
    generator:keep*) stalls=0 ;;
    generator:*) stalls=$((stalls + 1)) ;;
    resolver:keep*) ;;
    resolver:*) stalls=0 ;;
    esac
done
