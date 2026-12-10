#!/usr/bin/env bash
# Midlertidig: kopierer bygget designsystem fra en lokal checkout av Mattilsynet/design
# til automatisk henting er på plass. Bygg først der med `npm ci && npm run build`.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
design="${1:-$here/../../design}"

cp "$design/mtds/styles.css" "$design/mtds/styles.json" "$here/assets/"
echo "Kopierte designsystem $(DESIGN="$design" node -p "require(process.env.DESIGN + '/package.json').version" 2>/dev/null || echo '(ukjent versjon)') fra $design"
