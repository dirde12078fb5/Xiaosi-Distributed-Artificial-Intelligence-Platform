"""Generate the local SVG badges used in the README header."""

from html import escape
from pathlib import Path


OUTPUT = Path(__file__).resolve().parent / "readme-badges"
HEIGHT = 30

ICONS = {
    "python": (
        '<path d="M3 7V5a3 3 0 0 1 3-3h4a3 3 0 0 1 3 3v2H8a3 3 0 0 0-3 3V7z" fill="#83baff"/>'
        '<path d="M13 9v2a3 3 0 0 1-3 3H6a3 3 0 0 1-3-3V9h5a3 3 0 0 0 3-3v3z" fill="#ffd667"/>'
        '<circle cx="6" cy="4.5" r=".9" fill="#263047"/><circle cx="10" cy="11.5" r=".9" fill="#263047"/>'
    ),
    "platform": '<path d="M2 2h5v5H2zm7 0h5v5H9zM2 9h5v5H2zm7 0h5v5H9z" fill="#baa8ff"/>',
    "license": '<path d="M4 2h6l3 3v9H4zM10 2v3h3M6 9l2 2 3-4" fill="none" stroke="#c6b6ff" stroke-width="1.4" stroke-linejoin="round" stroke-linecap="round"/>',
    "languages": '<path d="m6 3-4 5 4 5m4-10 4 5-4 5" fill="none" stroke="#c6b6ff" stroke-width="1.6" stroke-linejoin="round" stroke-linecap="round"/>',
    "release": '<path d="M8 2v8m-3-3 3 3 3-3M3 12v2h10v-2" fill="none" stroke="#c6b6ff" stroke-width="1.6" stroke-linejoin="round" stroke-linecap="round"/>',
}

# Each entry contains the label, value, icon, label width, value width and accent.
BADGES = {
    "python": ("Python", "3.14", "python", 79, 46, "#315f90"),
    "platform": ("Windows · Linux · macOS", "", "platform", 193, 0, "#272436"),
    "license": ("License", "MIT", "license", 85, 43, "#286447"),
    "languages": ("Languages", "22", "languages", 99, 40, "#6043a0"),
    "release-zh": ("发行版", "Releases", "release", 73, 72, "#286447"),
    "release-en": ("Releases", "Download", "release", 89, 77, "#286447"),
    "rust": ("Rust", "29.13%", "#e79777", 65, 61, "#70443a"),
    "python-share": ("Python", "21.78%", "#65a7e9", 79, 61, "#315f90"),
    "go": ("Go", "6.09%", "#49c4dd", 49, 54, "#176477"),
    "javascript": ("JavaScript", "4.25%", "#f0d35d", 105, 54, "#6c551a"),
    "perl": ("Perl", "3.85%", "#a398f5", 61, 54, "#50477f"),
}


def render_badge(name, entry):
    label, value, icon, left, right, accent = entry
    width = left + right
    title = escape(f"{label} {value}".strip())
    if icon in ICONS:
        symbol = f'<g transform="translate(9 7)">{ICONS[icon]}</g>'
    else:
        symbol = f'<rect x="11" y="11" width="8" height="8" rx="2.5" fill="{icon}"/>'
    label_x = 29 if icon in ICONS else 25
    value_text = (
        f'<text x="{left + right / 2}" y="19.5" text-anchor="middle" fill="#ffffff">{escape(value)}</text>'
        if value else ""
    )
    accent_shape = (
        f'<path d="M{left} 0H{width - 15}A15 15 0 0 1 {width} 15'
        f'A15 15 0 0 1 {width - 15} 30H{left}Z" fill="{accent}"/>'
        if right else ""
    )
    accent_line = f"  {accent_shape}\n" if accent_shape else ""
    value_line = f"    {value_text}\n" if value_text else ""
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{HEIGHT}" viewBox="0 0 {width} {HEIGHT}" role="img" aria-label="{title}">
  <title>{title}</title>
  <rect width="{width}" height="{HEIGHT}" rx="15" fill="#272436"/>
{accent_line}  <path d="M15 .5H{width - 15}" stroke="#ffffff" stroke-opacity=".12"/>
  <rect x=".5" y=".5" width="{width - 1}" height="{HEIGHT - 1}" rx="14.5" fill="none" stroke="#74648e" stroke-opacity=".75"/>
  {symbol}
  <g font-family="Segoe UI, Noto Sans, Arial, sans-serif" font-size="13" font-weight="600">
    <text x="{label_x}" y="19.5" fill="#f3efff">{escape(label)}</text>
{value_line}  </g>
</svg>
'''
    (OUTPUT / f"{name}.svg").write_text(svg, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    OUTPUT.mkdir(parents=True, exist_ok=True)
    for badge_name, badge in BADGES.items():
        render_badge(badge_name, badge)
