#!/bin/sh
# Builds build.noindex/KeyGlance.app, where Spotlight does not list it. Pass --install to copy it to
# /Applications as well.
set -eu
cd "$(dirname "$0")/.."

xcodegen generate --quiet
xcodebuild -project KeyGlance.xcodeproj -scheme KeyGlance -configuration Release \
    -destination 'generic/platform=macOS' -derivedDataPath build.noindex/DerivedData -quiet build
app=build.noindex/KeyGlance.app
rm -rf "$app"
cp -R build.noindex/DerivedData/Build/Products/Release/KeyGlance.app "$app"
echo "Built $app"

if [ "${1:-}" = "--install" ]; then
    rm -rf /Applications/KeyGlance.app
    cp -R "$app" /Applications/KeyGlance.app
    echo "Installed /Applications/KeyGlance.app"
fi
