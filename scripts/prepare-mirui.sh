#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
rev=d624dda55a1f97a3652a09dc7005c668e5e37549
upstream=vendor/mirui
patch="$(pwd)/patches/analog-stick.patch"
if [ ! -d "$upstream/.git" ]; then
    mkdir -p vendor
    git init -q "$upstream"
    git -C "$upstream" remote add origin https://github.com/W-Mai/mirui.git
fi
if ! git -C "$upstream" cat-file -e "$rev^{commit}" 2>/dev/null; then
    git -C "$upstream" fetch --depth=1 origin "$rev"
fi
git -C "$upstream" checkout -q --detach "$rev"
if ! git -C "$upstream" apply --reverse --check "$patch" 2>/dev/null; then
    git -C "$upstream" apply "$patch"
fi
