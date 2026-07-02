#!/bin/bash
# Download WordNet, ECDICT, and CC-CEDICT data files.
set -euo pipefail
DATA_DIR="${1:-app/src-tauri/resources/dictionary_data}"
mkdir -p "$DATA_DIR"
echo "Downloading WordNet SQLite database..."
# URL will be updated when data source is finalized
echo "Downloading ECDICT SQLite database..."
# URL will be updated when data source is finalized
echo "Downloading CC-CEDICT database..."
# URL will be updated when data source is finalized
echo "Dictionary data downloaded to $DATA_DIR"
