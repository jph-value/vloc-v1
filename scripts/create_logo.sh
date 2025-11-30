#!/bin/bash
# Create a simple SVG logo as placeholder
# The user's actual logo image should replace this

cat > /home/fed/pvloct2/assets/logo.svg << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<svg width="256" height="256" viewBox="0 0 256 256" xmlns="http://www.w3.org/2000/svg">
  <circle cx="128" cy="128" r="120" fill="#2e3440" stroke="#d8dee9" stroke-width="8"/>
  <path d="M 128,8 A 120,120 0 0,1 128,248 A 120,120 0 0,0 128,8 Z" fill="#4a5f6d"/>
  <path d="M 128,8 A 120,120 0 0,0 128,248 A 120,120 0 0,1 128,8 Z" fill="#00d9ff"/>
  <circle cx="88" cy="88" r="8" fill="#ffffff"/>
  <circle cx="168" cy="168" r="8" fill="#ffffff"/>
</svg>
EOF

# Convert SVG to PNG if imagemagick is available
if command -v convert &> /dev/null; then
    convert /home/fed/pvloct2/assets/logo.svg -resize 256x256 /home/fed/pvloct2/assets/logo.png
    echo "Logo created at /home/fed/pvloct2/assets/logo.png"
else
    echo "ImageMagick not found - SVG logo created but not converted to PNG"
    echo "Please install imagemagick or manually save the user's logo to assets/logo.png"
fi
