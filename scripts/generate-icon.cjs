const sharp = require('sharp');
const fs = require('fs');
const path = require('path');

async function generateIcons() {
  const iconsDir = path.join(__dirname, '..', 'src-tauri', 'icons');

  // Ensure icons directory exists
  if (!fs.existsSync(iconsDir)) {
    fs.mkdirSync(iconsDir, { recursive: true });
  }

  // Create a simple colored square with "PM" text
  const svgImage = `
    <svg width="512" height="512" xmlns="http://www.w3.org/2000/svg">
      <rect width="512" height="512" fill="#646cff"/>
      <text x="256" y="340" font-family="Arial, sans-serif" font-size="200" font-weight="bold" fill="white" text-anchor="middle">PM</text>
    </svg>
  `;

  const buffer = Buffer.from(svgImage);

  try {
    // Generate PNG files
    await sharp(buffer)
      .resize(32, 32)
      .png()
      .toFile(path.join(iconsDir, '32x32.png'));

    await sharp(buffer)
      .resize(128, 128)
      .png()
      .toFile(path.join(iconsDir, '128x128.png'));

    await sharp(buffer)
      .resize(256, 256)
      .png()
      .toFile(path.join(iconsDir, '128x128@2x.png'));

    await sharp(buffer)
      .resize(512, 512)
      .png()
      .toFile(path.join(iconsDir, 'icon.png'));

    console.log('✅ PNG icons generated successfully');

    // For ICO, we'll use a workaround - copy the 256x256 PNG as a base
    console.log('⚠️  ICO file generation requires additional tools.');
    console.log('   Using PNG as fallback. You may need to convert manually.');

    // Copy the 256px PNG to icon.ico as a workaround
    fs.copyFileSync(
      path.join(iconsDir, '128x128@2x.png'),
      path.join(iconsDir, 'icon.ico.png')
    );

  } catch (error) {
    console.error('Error generating icons:', error);
    process.exit(1);
  }
}

generateIcons();
