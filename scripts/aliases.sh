#!/usr/bin/env bash

alias clippy="cargo clippy"
alias test="cargo test"

# Build a crate when its source changes, then run it. Fingerprints are held
# in this shell's environment so subsequent calls can reuse the binary.
_kv_build_and_run() {
	local crate="$1"
	shift

	local root
	root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)" || return 1
	local crate_dir="$root/crates/$crate"
	[[ -d "$crate_dir" ]] || crate_dir="$root/$crate"
	if [[ ! -d "$crate_dir" ]]; then
		# The Cargo package name may differ from its workspace directory name.
		local manifest_path
		manifest_path="$(cd "$root" && cargo metadata --no-deps --format-version 1 2>/dev/null |
			python3 -c 'import json, sys; name=sys.argv[1]; data=json.load(sys.stdin); print(next((p["manifest_path"] for p in data["packages"] if p["name"] == name), ""))' "$crate" 2>/dev/null)" || manifest_path=""
		if [[ -n "$manifest_path" && -f "$manifest_path" ]]; then
			crate_dir="$(dirname "$manifest_path")"
		fi
	fi
	[[ -d "$crate_dir" ]] || {
		printf 'Crate directory not found: %s\n' "$crate" >&2
		return 1
	}

	local hash_cmd
	if command -v sha256sum >/dev/null 2>&1; then
		hash_cmd=(sha256sum)
	else
		hash_cmd=(shasum -a 256)
	fi

	local fingerprint_var="KV_${crate^^}_BUILD_FINGERPRINT"
	local fingerprint
	fingerprint="$(
		{
			[[ -f "$root/Cargo.toml" ]] && printf '%s\n' "$root/Cargo.toml"
			[[ -f "$root/Cargo.lock" ]] && printf '%s\n' "$root/Cargo.lock"
			find "$crate_dir" -type f -print
		} | LC_ALL=C sort | while IFS= read -r file; do
			"${hash_cmd[@]}" "$file"
		done | "${hash_cmd[@]}" | awk '{print $1}'
	)" || return 1

	local target_dir="${CARGO_TARGET_DIR:-$root/target}"
	local binary="$target_dir/debug/$crate"
	if [[ "${!fingerprint_var:-}" != "$fingerprint" || ! -x "$binary" ]]; then
		(cd "$root" && cargo build -p "$crate") || return $?
		printf -v "$fingerprint_var" '%s' "$fingerprint"
	fi

	"$binary" "$@"
}

client() { _kv_build_and_run kv_client "$@"; }
server() { _kv_build_and_run kv_server "$@"; }
