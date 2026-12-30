#!/bin/bash
set -euo pipefail
umask 077
cd /workspace/NevroTick
D="$(dirname "$(realpath "$0")")"
source "$D/../activate-tools.sh"
V="$(realpath -e "$NEVROTICK_VENDOR")"
R="$NEVROTICK_TOOLCHAIN"
export LIBMOUNT_FORCE_MOUNT2=always
batch="$(mktemp -d "$D/batches/deps.XXXXXXXX")"
mkdir "$batch/results"
quota="$(mktemp -d "$D/scratch/quota.XXXXXXXX")"
trap 'rmdir "$quota"' EXIT
unshare --user --map-root-user --mount --propagation private -- bash -ceu '
mount -t tmpfs -o size=480m,nr_inodes=16384,mode=0700,nodev,nosuid,noexec tmpfs "$1"
exec unshare --map-user="$4" --map-group="$5" -- python3 -I -B "$2/metadata.py" --acquisition-root "$1" --cargo-home "$6/metadata" --receipt "$6/metadata.json" --deny /workspace/.nevrotick-cloud/cargo/bin/cargo-deny --toolchain-dir "$3"
' metadata "$quota" "$D" "$R" "$(id -u)" "$(id -g)" "$batch"

python3 -B scripts/verify.py --lane dependencies --vendor-dir "$V" --scratch-root "$D/scratch" \
  --toolchain-dir "$R" --deny /workspace/.nevrotick-cloud/cargo/bin/cargo-deny \
  --advisory-receipt "$batch/metadata.json" --json "$batch/results/dependencies.json"
ln -s "$batch" "$batch/admit"
mv -T "$batch/admit" "$D/admission"
python3 -I -B "$D/dependency-status.py"
