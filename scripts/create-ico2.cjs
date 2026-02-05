const toIco = require('to-ico');
const fs = require('fs');
const path = require('path');

async function createIco() {
  const iconsDir = path.join(__dirname, '..', 'src-tauri', 'icons');
  const pngPath = path.join(iconsDir, 'icon.png');
  const icoPath = path.join(iconsDir, 'icon.ico');

  try {
    const input = [fs.readFileSync(pngPath)];
    const buf = await toIco(input);
    fs.writeFileSync(icoPath, buf);
    console.log('✅ icon.ico created successfully');
  } catch (error) {
    console.error('Error creating ICO:', error);
    process.exit(1);
  }
}

createIco();
