#!/usr/bin/env bash
# SPDX-License-Identifier: CECILL-2.1 OR AGPL-3.0-or-later
# Build the n4ds MEX and smoke-test it with Octave. MATLAB users run build.m + smoke.m
# the same way. The smoke requires Octave and its development tools.
set -euo pipefail

ds_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
export PATH="${HOME}/.cargo/bin:${PATH}"

if ! command -v octave >/dev/null 2>&1 || ! command -v mkoctfile >/dev/null 2>&1; then
  echo "Octave and mkoctfile are required for the MATLAB/Octave smoke test." >&2
  exit 1
fi

target_dir="${CARGO_TARGET_DIR:-${ds_root}/target}"
# Resolve relative target directories from the same directory as the Cargo build.
if [[ "$target_dir" != /* ]]; then
  target_dir="${ds_root}/${target_dir}"
fi
export CARGO_TARGET_DIR="$target_dir"

echo ">> building nirs4all-datasets-capi (release)"
( cd "${ds_root}" && cargo build --locked -p nirs4all-datasets-capi --release )

export N4DS_INCLUDE="${ds_root}/crates/nirs4all-datasets-capi/include"
export N4DS_CAPI_DIR="${target_dir}/release"

cd "${ds_root}/bindings/matlab"
echo ">> mex build"
octave --no-gui --norc --eval "build"
echo ">> smoke"
octave --no-gui --norc --path "$(pwd)" --eval "run('smoke.m')"
