#!/usr/bin/env bash
# Runs Clippy and test coverage for Prova, then sends everything to a SonarQube
# server through the sonar-scanner-cli container (Linux / macOS).
#
#   export SONAR_TOKEN=squ_...
#   ./scripts/sonar-scan.sh
#
# Optional environment variables:
#   SONAR_HOST_URL        server address seen from the container
#                         (default: http://host.docker.internal:9000 = host's localhost:9000)
#   SONAR_DOCKER_NETWORK  docker network of the SonarQube container
#                         (then use e.g. SONAR_HOST_URL=http://sonarqube:9000)
#   SKIP_CLIPPY=1 / SKIP_COVERAGE=1
set -euo pipefail

cd "$(dirname "$0")/.."
repo_root="$(pwd)"

: "${SONAR_TOKEN:?No token. export SONAR_TOKEN=...}"
host_url="${SONAR_HOST_URL:-http://host.docker.internal:9000}"
network="${SONAR_DOCKER_NETWORK:-}"

for cmd in cargo docker; do
  command -v "$cmd" >/dev/null || { echo "'$cmd' is not on PATH." >&2; exit 1; }
done

if [ -z "${SKIP_CLIPPY:-}" ]; then
  echo "==> cargo clippy -> clippy.json"
  cargo clippy --all-targets --message-format=json > clippy.json
fi

if [ -z "${SKIP_COVERAGE:-}" ]; then
  cargo llvm-cov --version >/dev/null 2>&1 || {
    echo "cargo-llvm-cov is missing: rustup component add llvm-tools-preview && cargo install cargo-llvm-cov" >&2
    exit 1
  }
  echo "==> cargo llvm-cov -> lcov.info"
  cargo llvm-cov --lcov --output-path lcov.info
  # SF:/home/.../prova/src/lib.rs -> SF:/usr/src/src/lib.rs
  sed -i.bak "s|^SF:${repo_root}/|SF:/usr/src/|" lcov.info && rm -f lcov.info.bak
fi

echo "==> Running sonar-scanner-cli in Docker"
net_args=(--add-host host.docker.internal:host-gateway)
[ -n "$network" ] && net_args=(--network "$network")
docker run --rm "${net_args[@]}" \
  -e SONAR_HOST_URL="$host_url" -e SONAR_TOKEN \
  -v "$repo_root:/usr/src" \
  sonarsource/sonar-scanner-cli

key="$(sed -n 's/^sonar.projectKey=//p' sonar-project.properties)"
echo "Done. Results: http://localhost:9000/dashboard?id=$key"
