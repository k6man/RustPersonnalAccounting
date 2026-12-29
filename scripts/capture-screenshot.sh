#!/bin/bash
# Script de capture d'écran pour l'application GPUI
# Usage: ./capture-screenshot.sh [nom_fichier]

set -e

NOM_FICHIER="${1:-dashboard-screenshot.png}"
APP_PID=""

# Fonction de nettoyage
cleanup() {
    if [ -n "$APP_PID" ]; then
        kill "$APP_PID" 2>/dev/null || true
    fi
}
trap cleanup EXIT

# Compile l'application
cd /Users/k6man/LLM_workspace/RustPersonnalAccounting
cargo build -p rpa-gui --bin rpa-tui 2>/dev/null

# Lance l'application en arrière-plan
./target/debug/rpa-tui &
APP_PID=$!

# Attend que la fenêtre s'ouvre (3 secondes)
echo "Attente de l'ouverture de la fenêtre..."
sleep 3

# Capture l'écran (zone centrale approximative pour la fenêtre GPUI)
echo "Capture de l'écran..."
# Sur macOS, screencapture capture l'écran entier
# On peut crops plus tard avec ImageMagick si nécessaire
screencapture -x "$NOM_FICHIER"

echo "Screenshot sauvegardé : $NOM_FICHIER"
echo "Pour crops la fenêtre : magick $NOM_FICHIER -crop 1000x800+250+100 ${NOM_FICHIER%.png}-cropped.png"
