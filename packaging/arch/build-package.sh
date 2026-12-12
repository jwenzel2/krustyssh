#!/usr/bin/env bash
# Build the Arch package from the local tree and drop it in one place:
#   ~/Projects/krustyssh-packages/            <- current package only
#   ~/Projects/krustyssh-packages/old/        <- previous versions
# Usage: packaging/arch/build-package.sh   (then: sudo pacman -U <printed path>)
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
dest="${KRUSTYSSH_PKGDEST:-$HOME/Projects/krustyssh-packages}"
mkdir -p "$dest/old"

# Archive earlier builds so only the new one sits at the top level.
shopt -s nullglob
for old in "$dest"/krustyssh-*.pkg.tar.* "$here"/krustyssh-*.pkg.tar.*; do
    mv -f "$old" "$dest/old/"
done

cd "$here"
PKGDEST="$dest" makepkg -f --cleanbuild --noconfirm "$@"
rm -rf "$here/src" "$here/pkg"

pkg=( "$dest"/krustyssh-*.pkg.tar.zst )
echo
echo "Built: ${pkg[0]}"
echo "Install with: sudo pacman -U '${pkg[0]}'"
