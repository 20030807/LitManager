import math
import os
import struct
import zlib

try:
    from PIL import Image, ImageDraw
    HAS_PIL = True
except ImportError:
    HAS_PIL = False


def make_icon_pil(size: int) -> "Image.Image":
    scale = 4
    s = size * scale
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    # Rounded macOS/iOS squircle background gradient
    pad = int(s * 0.06)
    r = int(s * 0.22)
    mask = Image.new("L", (s, s), 0)
    mdraw = ImageDraw.Draw(mask)
    mdraw.rounded_rectangle([pad, pad, s - pad, s - pad], radius=r, fill=255)

    grad = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    px = grad.load()
    for y in range(s):
        ty = y / (s - 1)
        for x in range(s):
            tx = x / (s - 1)
            # Luminous Apple liquid glass blue-indigo-cyan gradient
            rr = int(20 + 68 * (1 - ty) * 0.5 + 78 * tx * ty)
            gg = int(128 + 86 * (1 - tx) * (1 - ty) + 28 * ty)
            bb = int(255 - 18 * ty + 0 * tx)
            # Soft glowing specular highlight top-left
            d = math.hypot(tx - 0.26, ty - 0.22)
            glow = max(0.0, 1.0 - d / 0.52) ** 2.2
            rr = min(255, int(rr + glow * 135))
            gg = min(255, int(gg + glow * 115))
            bb = min(255, int(bb + glow * 75))
            # Soft violet lower-right aurora
            d2 = math.hypot(tx - 0.78, ty - 0.80)
            glow2 = max(0.0, 1.0 - d2 / 0.55) ** 2.0
            rr = min(255, int(rr + glow2 * 95))
            gg = max(0, int(gg - glow2 * 25))
            px[x, y] = (rr, gg, bb, 255)

    img.paste(grad, (0, 0), mask)

    # Glass rim highlight
    draw.rounded_rectangle(
        [pad + int(s * 0.012), pad + int(s * 0.012), s - pad - int(s * 0.012), s - pad - int(s * 0.012)],
        radius=max(1, r - int(s * 0.012)),
        outline=(255, 255, 255, 190),
        width=max(2, int(s * 0.018)),
    )

    # Inner frosted stacked paper card (back)
    b_pad_x = int(s * 0.28)
    b_top = int(s * 0.20)
    b_right = int(s * 0.76)
    b_bot = int(s * 0.72)
    draw.rounded_rectangle(
        [b_pad_x, b_top, b_right, b_bot],
        radius=int(s * 0.06),
        fill=(255, 255, 255, 110),
        outline=(255, 255, 255, 190),
        width=max(1, int(s * 0.012)),
    )

    # Front frosted glass document page
    f_left = int(s * 0.23)
    f_top = int(s * 0.27)
    f_right = int(s * 0.71)
    f_bot = int(s * 0.80)
    draw.rounded_rectangle(
        [f_left, f_top, f_right, f_bot],
        radius=int(s * 0.065),
        fill=(255, 255, 255, 232),
        outline=(255, 255, 255, 255),
        width=max(2, int(s * 0.014)),
    )

    # Clean document lines
    line_x1 = int(s * 0.31)
    line_h = max(2, int(s * 0.032))
    lines = [
        (0.39, 0.62, (10, 132, 255, 220)),
        (0.47, 0.63, (71, 85, 105, 150)),
        (0.55, 0.57, (71, 85, 105, 120)),
        (0.63, 0.50, (71, 85, 105, 95)),
    ]
    for ly, lx2, col in lines:
        y = int(s * ly)
        draw.rounded_rectangle([line_x1, y, int(s * lx2), y + line_h], radius=line_h // 2, fill=col)

    # Emerald liquid check badge bottom-right
    cx, cy = int(s * 0.68), int(s * 0.70)
    cr = int(s * 0.145)
    draw.ellipse(
        [cx - cr - int(s * 0.018), cy - cr - int(s * 0.018), cx + cr + int(s * 0.018), cy + cr + int(s * 0.018)],
        fill=(255, 255, 255, 235),
    )
    draw.ellipse([cx - cr, cy - cr, cx + cr, cy + cr], fill=(16, 185, 129, 255))
    # White checkmark
    w = max(3, int(s * 0.036))
    draw.line(
        [
            (cx - int(cr * 0.44), cy + int(cr * 0.04)),
            (cx - int(cr * 0.10), cy + int(cr * 0.36)),
            (cx + int(cr * 0.46), cy - int(cr * 0.32)),
        ],
        fill=(255, 255, 255, 255),
        width=w,
        joint="curve",
    )

    return img.resize((size, size), Image.LANCZOS)


def main():
    root = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
    asset_dir = os.path.join(root, "assets")
    pub_dir = os.path.join(root, "public")
    os.makedirs(asset_dir, exist_ok=True)
    os.makedirs(pub_dir, exist_ok=True)

    if not HAS_PIL:
        raise RuntimeError("Pillow not installed")

    for sz, fname in [
        (192, os.path.join(asset_dir, "icon-192.png")),
        (192, os.path.join(pub_dir, "icon-192.png")),
        (512, os.path.join(pub_dir, "icon-512.png")),
    ]:
        make_icon_pil(sz).save(fname, "PNG")

    ico_imgs = [make_icon_pil(sz) for sz in (256, 128, 64, 48, 32, 16)]
    ico_imgs[0].save(
        os.path.join(asset_dir, "icon.ico"),
        format="ICO",
        sizes=[(256, 256), (128, 128), (64, 64), (48, 48), (32, 32), (16, 16)],
        append_images=ico_imgs[1:],
    )
    print("Icons generated successfully!")


if __name__ == "__main__":
    main()
