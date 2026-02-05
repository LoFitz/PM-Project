from PIL import Image
import sys

# Create a simple 256x256 icon
size = 256
img = Image.new('RGB', (size, size), color='#646cff')

# Save as ICO with multiple sizes
img.save('icons/icon.ico', format='ICO', sizes=[(16,16), (32,32), (48,48), (64,64), (128,128), (256,256)])
print("Icon created successfully!")
