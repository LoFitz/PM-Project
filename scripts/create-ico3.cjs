const toIco = require('to-ico');
const sharp = require('sharp');
const fs = require('fs');
const path = require('path');

async function createIco() {
  const iconsDir = path.join(__dirname, '..', 'src-tauri', 'icons');
  const pngPath = path.join(iconsDir, 'icon.png');
  const icoPath = path.join(iconsDir, 'icon.ico');

  try {
    // Create multiple sizes for better ICO compatibility
    const size256 = await sharp(pngPath).resize(256, 256).png().toBuffer();
    const size64 = await sharp(pngPath).resize(64, 64).png().toBuffer();
    const size32 = await sharp(pngPath).resize(32, 32).png().toBuffer();
    const size16 = await sharp(pngPath).resize(16, 16).png().toBuffer();

    const buf = await toIco([size16, size32, size64, size256]);
    fs.writeFileSync(icoPath, buf);
    console.log('✅ icon.ico created successfully with multiple sizes');
  } catch (error) {
    console.error('Error creating ICO:', error);
    process.exit(1);
  }
}

createIco();
