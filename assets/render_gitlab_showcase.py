"""Render the GitLab community card showcase from the original PNG.

Run with Python and Pillow from any directory.
"""

from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont, ImageOps


ASSETS = Path(__file__).resolve().parent
SCALE = 2
WIDTH, HEIGHT = 1100, 410
SIZE = (WIDTH * SCALE, HEIGHT * SCALE)


def ui_font(size, semibold=False, chinese=False):
    if chinese:
        names = (
            ["C:/Windows/Fonts/msyhbd.ttc", "/System/Library/Fonts/PingFang.ttc",
             "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc"]
            if semibold else
            ["C:/Windows/Fonts/msyh.ttc", "/System/Library/Fonts/PingFang.ttc",
             "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"]
        )
    else:
        names = (
        ["C:/Windows/Fonts/seguisb.ttf", "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
         "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"]
        if semibold else
        ["C:/Windows/Fonts/segoeui.ttf", "/System/Library/Fonts/Supplemental/Arial.ttf",
         "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]
        )
    for name in names:
        try:
            return ImageFont.truetype(name, size * SCALE)
        except OSError:
            continue
    if chinese:
        raise RuntimeError("A Chinese font is required to render the Chinese card.")
    return ImageFont.load_default(size=size * SCALE)


def box(x0, y0, x1, y1):
    return tuple(round(value * SCALE) for value in (x0, y0, x1, y1))


def render(chinese=False):
    gradient = Image.linear_gradient("L").resize(SIZE)
    canvas = ImageOps.colorize(gradient, "#191725", "#0d101a").convert("RGBA")

    glow = Image.new("RGBA", SIZE)
    glow_draw = ImageDraw.Draw(glow)
    glow_draw.ellipse(box(655, -180, 1160, 440), fill=(111, 65, 230, 100))
    glow_draw.ellipse(box(-210, 260, 375, 600), fill=(75, 45, 155, 65))
    canvas = Image.alpha_composite(canvas, glow.filter(ImageFilter.GaussianBlur(85 * SCALE)))

    texture = Image.new("RGBA", SIZE)
    texture_draw = ImageDraw.Draw(texture)
    for y in range(20, HEIGHT, 20):
        for x in range(20, WIDTH, 20):
            texture_draw.ellipse(box(x, y, x + 1, y + 1), fill=(203, 191, 255, 34))
    for offset in range(0, 180, 22):
        texture_draw.line(box(620 + offset, 410, 990 + offset, 0), fill=(178, 150, 255, 23), width=SCALE)
    canvas = Image.alpha_composite(canvas, texture)

    # Keep the original card intact inside a softly framed preview.
    with Image.open(ASSETS / "gitlab-artisan-card.png") as source:
        card = source.convert("RGBA").crop((26, 20, 552, 744))
    card = card.resize(box(0, 0, 264, 364)[2:], Image.Resampling.LANCZOS)
    card_mask = Image.new("L", card.size)
    ImageDraw.Draw(card_mask).rounded_rectangle((0, 0, card.width - 1, card.height - 1),
                                                radius=17 * SCALE, fill=255)
    shadow = Image.new("RGBA", SIZE)
    ImageDraw.Draw(shadow).rounded_rectangle(box(777, 31, 1049, 403), radius=22 * SCALE,
                                              fill=(0, 0, 0, 155))
    canvas = Image.alpha_composite(canvas, shadow.filter(ImageFilter.GaussianBlur(13 * SCALE)))
    canvas.paste(card, box(781, 23, 1045, 387)[:2], card_mask)

    draw = ImageDraw.Draw(canvas)
    draw.rounded_rectangle(box(1, 1, WIDTH - 2, HEIGHT - 2), radius=22 * SCALE,
                           outline="#55486e", width=SCALE)
    draw.rounded_rectangle(box(58, 55, 76, 73), radius=5 * SCALE, fill="#8256e8")
    draw.polygon([box(67, 58, 67, 58)[:2], box(73, 64, 73, 64)[:2],
                  box(67, 70, 67, 70)[:2], box(61, 64, 61, 64)[:2]], fill="#eee7ff")
    eyebrow = "小思  /  GitLab 社区" if chinese else "XIAO SI  /  GITLAB COMMUNITY"
    subtitle = "在 GitLab 的第三年" if chinese else "Year three on GitLab"
    joined = "2024 年 3 月加入" if chinese else "Joined Mar 2024"
    draw.text(box(88, 55, 88, 55)[:2], eyebrow, font=ui_font(16, True, chinese), fill="#c6b6ff", anchor="lt")
    draw.text(box(56, 104, 56, 104)[:2], "Artisan", font=ui_font(68, True), fill="#f3efff", anchor="lt")
    draw.text(box(60, 196, 60, 196)[:2], subtitle, font=ui_font(25, chinese=chinese), fill="#c7c1d9", anchor="lt")
    draw.line(box(60, 259, 563, 259), fill="#514465", width=SCALE)
    draw.rounded_rectangle(box(60, 284, 267, 324), radius=20 * SCALE, fill="#302548",
                           outline="#72579f", width=SCALE)
    draw.ellipse(box(76, 299, 84, 307), fill="#b99bff")
    draw.text(box(96, 295, 96, 295)[:2], joined, font=ui_font(17, True, chinese),
              fill="#e1d6ff", anchor="lt")

    canvas = canvas.resize((WIDTH, HEIGHT), Image.Resampling.LANCZOS)
    mask = Image.new("L", canvas.size)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, WIDTH - 1, HEIGHT - 1), radius=22, fill=255)
    canvas.putalpha(mask)
    name = "gitlab-artisan-showcase.zh.png" if chinese else "gitlab-artisan-showcase.png"
    canvas.save(ASSETS / name, optimize=True)


if __name__ == "__main__":
    render()
    render(chinese=True)
