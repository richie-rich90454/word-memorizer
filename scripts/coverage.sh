#!/bin/bash
# Run tests with coverage reporting.
set -euo pipefail
echo "Running tests with coverage..."
cargo tarpaulin --workspace --exclude word-memorizer --out html --output-dir coverage/
echo "Coverage report: coverage/tarpaulin-report.html"
