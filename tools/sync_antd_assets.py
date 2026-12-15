#!/usr/bin/env python3
"""Syncs official Ant Design SVG icons, illustrations, brand logo, and 71 overview covers
from local `.ref/ant-design` and `.ref/ant-design-icons` into Rust modules and SVG assets.

Zero external dependencies (Python 3.10+ stdlib only).
"""

from __future__ import annotations

import concurrent.futures
import glob
import os
import re
import subprocess
import sys
import urllib.request
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def resolve_ref_root() -> Path:
    local_ref = ROOT / ".ref"
    if local_ref.exists():
        return local_ref
    try:
        common = subprocess.check_output(
            ["git", "-C", str(ROOT), "rev-parse", "--git-common-dir"],
            text=True,
            stderr=subprocess.DEVNULL,
        ).strip()
        if common:
            common_path = Path(common)
            if not common_path.is_absolute():
                common_path = (ROOT / common_path).resolve()
            cand = common_path.parent / ".ref"
            if cand.exists():
                return cand
    except Exception:
        pass
    return local_ref


REF_ROOT = resolve_ref_root()
REF_ANTD = REF_ROOT / "ant-design"
REF_ICONS = REF_ROOT / "ant-design-icons" / "packages" / "icons-svg" / "svg"

CORE_ICONS_RS = ROOT / "crates" / "antd-primitives" / "src" / "core_icons.rs"
ICONS_DIR = ROOT / "crates" / "antd-widgets" / "src" / "icons"
CRATE_SVG_DIR = ROOT / "crates" / "antd-widgets" / "assets" / "svg"
GALLERY_COVERS_DIR = ROOT / "examples" / "antd-gallery" / "assets" / "covers"
GALLERY_COVERS_RS = ROOT / "examples" / "antd-gallery" / "src" / "official_covers.rs"

ANT_LOGO_URL = "https://gw.alipayobjects.com/zos/rmsportal/KDpgvguMpGfqaHPjicRK.svg"

# (RUST_CONST_NAME, antd_display_name, theme_dir, svg_stem)
OUTLINED_SPECS: list[tuple[str, str, str, str]] = [
    # Directional & UI Controls (backwards-compatible names first)
    ("UP", "UpOutlined", "outlined", "up"),
    ("DOWN", "DownOutlined", "outlined", "down"),
    ("LEFT", "LeftOutlined", "outlined", "left"),
    ("RIGHT", "RightOutlined", "outlined", "right"),
    ("DOUBLE_LEFT", "DoubleLeftOutlined", "outlined", "double-left"),
    ("DOUBLE_RIGHT", "DoubleRightOutlined", "outlined", "double-right"),
    ("ARROW_UP", "ArrowUpOutlined", "outlined", "arrow-up"),
    ("ARROW_DOWN", "ArrowDownOutlined", "outlined", "arrow-down"),
    ("ARROW_LEFT", "ArrowLeftOutlined", "outlined", "arrow-left"),
    ("ARROW_RIGHT", "ArrowRightOutlined", "outlined", "arrow-right"),
    ("MENU_FOLD", "MenuFoldOutlined", "outlined", "menu-fold"),
    ("MENU_UNFOLD", "MenuUnfoldOutlined", "outlined", "menu-unfold"),
    ("MENU", "MenuOutlined", "outlined", "menu"),
    ("SWAP", "SwapOutlined", "outlined", "swap"),
    ("SWAP_RIGHT", "SwapRightOutlined", "outlined", "swap-right"),
    ("FULLSCREEN", "FullscreenOutlined", "outlined", "fullscreen"),
    ("FULLSCREEN_EXIT", "FullscreenExitOutlined", "outlined", "fullscreen-exit"),
    # Actions & Feedback
    ("PLUS", "PlusOutlined", "outlined", "plus"),
    ("MINUS", "MinusOutlined", "outlined", "minus"),
    ("CLOSE", "CloseOutlined", "outlined", "close"),
    ("CHECK", "CheckOutlined", "outlined", "check"),
    ("CLOSE_CIRCLE", "CloseCircleOutlined", "outlined", "close-circle"),
    ("CHECK_CIRCLE", "CheckCircleOutlined", "outlined", "check-circle"),
    ("INFO_CIRCLE", "InfoCircleOutlined", "outlined", "info-circle"),
    ("EXCLAMATION_CIRCLE", "ExclamationCircleOutlined", "outlined", "exclamation-circle"),
    ("QUESTION_CIRCLE", "QuestionCircleOutlined", "outlined", "question-circle"),
    ("PLUS_CIRCLE", "PlusCircleOutlined", "outlined", "plus-circle"),
    ("MINUS_CIRCLE", "MinusCircleOutlined", "outlined", "minus-circle"),
    ("LOADING", "LoadingOutlined", "outlined", "loading"),
    ("LOADING_3_QUARTERS", "Loading3QuartersOutlined", "outlined", "loading-3-quarters"),
    ("SYNC", "SyncOutlined", "outlined", "sync"),
    ("SEARCH", "SearchOutlined", "outlined", "search"),
    ("EYE", "EyeOutlined", "outlined", "eye"),
    ("EYE_INVISIBLE", "EyeInvisibleOutlined", "outlined", "eye-invisible"),
    ("COPY", "CopyOutlined", "outlined", "copy"),
    ("EDIT", "EditOutlined", "outlined", "edit"),
    ("DELETE", "DeleteOutlined", "outlined", "delete"),
    ("RELOAD", "ReloadOutlined", "outlined", "reload"),
    ("DOWNLOAD", "DownloadOutlined", "outlined", "download"),
    ("UPLOAD", "UploadOutlined", "outlined", "upload"),
    ("INBOX", "InboxOutlined", "outlined", "inbox"),
    ("FILTER", "FilterOutlined", "outlined", "filter"),
    ("MORE", "MoreOutlined", "outlined", "more"),
    ("LINK_ICON", "LinkOutlined", "outlined", "link"),
    ("PAPER_CLIP", "PaperClipOutlined", "outlined", "paper-clip"),
    ("ROTATE_LEFT", "RotateLeftOutlined", "outlined", "rotate-left"),
    ("ROTATE_RIGHT", "RotateRightOutlined", "outlined", "rotate-right"),
    ("ZOOM_IN", "ZoomInOutlined", "outlined", "zoom-in"),
    ("ZOOM_OUT", "ZoomOutOutlined", "outlined", "zoom-out"),
    # Objects, Navigation & Business
    ("HOME", "HomeOutlined", "outlined", "home"),
    ("DASHBOARD", "DashboardOutlined", "outlined", "dashboard"),
    ("SETTING", "SettingOutlined", "outlined", "setting"),
    ("USER", "UserOutlined", "outlined", "user"),
    ("SOLUTION", "SolutionOutlined", "outlined", "solution"),
    ("TEAM", "TeamOutlined", "outlined", "team"),
    ("BELL", "BellOutlined", "outlined", "bell"),
    ("MAIL", "MailOutlined", "outlined", "mail"),
    ("CALENDAR", "CalendarOutlined", "outlined", "calendar"),
    ("CLOCK_CIRCLE", "ClockCircleOutlined", "outlined", "clock-circle"),
    ("STAR", "StarOutlined", "outlined", "star"),
    ("HEART", "HeartOutlined", "outlined", "heart"),
    ("FOLDER", "FolderOutlined", "outlined", "folder"),
    ("FOLDER_OPEN", "FolderOpenOutlined", "outlined", "folder-open"),
    ("FILE_TEXT", "FileTextOutlined", "outlined", "file-text"),
    ("TABLE_ICON", "TableOutlined", "outlined", "table"),
    ("FORM_ICON", "FormOutlined", "outlined", "form"),
    ("HOLDER_ICON", "HolderOutlined", "outlined", "holder"),
    ("APPSTORE", "AppstoreOutlined", "outlined", "appstore"),
    ("SUN", "SunOutlined", "outlined", "sun"),
    ("MOON", "MoonOutlined", "outlined", "moon"),
    ("COMPRESS", "CompressOutlined", "outlined", "compress"),
    ("LOCK", "LockOutlined", "outlined", "lock"),
    ("UNLOCK", "UnlockOutlined", "outlined", "unlock"),
    ("TAG_ICON", "TagOutlined", "outlined", "tag"),
    ("PICTURE", "PictureOutlined", "outlined", "picture"),
    ("QRCODE_ICON", "QrcodeOutlined", "outlined", "qrcode"),
    ("BULB", "BulbOutlined", "outlined", "bulb"),
    # Documentation & Extended UI
    ("ANT_DESIGN", "AntDesignOutlined", "outlined", "ant-design"),
    ("CODE", "CodeOutlined", "outlined", "code"),
    ("BUG", "BugOutlined", "outlined", "bug"),
    ("THUNDERBOLT", "ThunderboltOutlined", "outlined", "thunderbolt"),
    ("GITHUB", "GithubOutlined", "outlined", "github"),
    ("GLOBAL", "GlobalOutlined", "outlined", "global"),
    ("BG_COLORS", "BgColorsOutlined", "outlined", "bg-colors"),
    ("EXPAND", "ExpandOutlined", "outlined", "expand"),
    ("VERTICAL_ALIGN_TOP", "VerticalAlignTopOutlined", "outlined", "vertical-align-top"),
    ("ELLIPSIS", "EllipsisOutlined", "outlined", "ellipsis"),
    ("SMILE", "SmileOutlined", "outlined", "smile"),
    ("FROWN", "FrownOutlined", "outlined", "frown"),
    ("CLOUD_UPLOAD", "CloudUploadOutlined", "outlined", "cloud-upload"),
    ("CLOUD_DOWNLOAD", "CloudDownloadOutlined", "outlined", "cloud-download"),
    ("CUSTOMER_SERVICE", "CustomerServiceOutlined", "outlined", "customer-service"),
    ("AUDIO", "AudioOutlined", "outlined", "audio"),
    ("COMMENT", "CommentOutlined", "outlined", "comment"),
    ("MESSAGE", "MessageOutlined", "outlined", "message"),
    ("NOTIFICATION", "NotificationOutlined", "outlined", "notification"),
    ("PLAY_CIRCLE", "PlayCircleOutlined", "outlined", "play-circle"),
    ("PAUSE_CIRCLE", "PauseCircleOutlined", "outlined", "pause-circle"),
    ("CAMERA", "CameraOutlined", "outlined", "camera"),
    ("COMPASS", "CompassOutlined", "outlined", "compass"),
    ("CONTAINER", "ContainerOutlined", "outlined", "container"),
    ("ENVIRONMENT", "EnvironmentOutlined", "outlined", "environment"),
    ("PHONE", "PhoneOutlined", "outlined", "phone"),
    ("SHOPPING_CART", "ShoppingCartOutlined", "outlined", "shopping-cart"),
    ("GIFT", "GiftOutlined", "outlined", "gift"),
    ("TROPHY", "TrophyOutlined", "outlined", "trophy"),
    ("CROWN", "CrownOutlined", "outlined", "crown"),
    ("FIRE", "FireOutlined", "outlined", "fire"),
    ("ROCKET", "RocketOutlined", "outlined", "rocket"),
    ("API", "ApiOutlined", "outlined", "api"),
    ("BRANCHES", "BranchesOutlined", "outlined", "branches"),
    ("CLOUD", "CloudOutlined", "outlined", "cloud"),
    ("DATABASE", "DatabaseOutlined", "outlined", "database"),
    ("DESKTOP", "DesktopOutlined", "outlined", "desktop"),
    ("LAPTOP", "LaptopOutlined", "outlined", "laptop"),
    ("MOBILE", "MobileOutlined", "outlined", "mobile"),
    ("SAFETY", "SafetyOutlined", "outlined", "safety"),
    ("KEY", "KeyOutlined", "outlined", "key"),
    ("PRINTER", "PrinterOutlined", "outlined", "printer"),
    ("SAVE", "SaveOutlined", "outlined", "save"),
    ("SEND", "SendOutlined", "outlined", "send"),
    ("SHARE_ALT", "ShareAltOutlined", "outlined", "share-alt"),
    ("EXPORT", "ExportOutlined", "outlined", "export"),
    ("IMPORT", "ImportOutlined", "outlined", "import"),
    ("SCISSOR", "ScissorOutlined", "outlined", "scissor"),
    ("SORT_ASCENDING", "SortAscendingOutlined", "outlined", "sort-ascending"),
    ("SORT_DESCENDING", "SortDescendingOutlined", "outlined", "sort-descending"),
    ("ORDERED_LIST", "OrderedListOutlined", "outlined", "ordered-list"),
    ("UNORDERED_LIST", "UnorderedListOutlined", "outlined", "unordered-list"),
    ("ALIGN_LEFT", "AlignLeftOutlined", "outlined", "align-left"),
    ("ALIGN_CENTER", "AlignCenterOutlined", "outlined", "align-center"),
    ("ALIGN_RIGHT", "AlignRightOutlined", "outlined", "align-right"),
    ("BOLD", "BoldOutlined", "outlined", "bold"),
    ("ITALIC", "ItalicOutlined", "outlined", "italic"),
    ("UNDERLINE", "UnderlineOutlined", "outlined", "underline"),
    ("FONT_SIZE", "FontSizeOutlined", "outlined", "font-size"),
    ("HIGHLIGHT", "HighlightOutlined", "outlined", "highlight"),
    ("TRANSLATION", "TranslationOutlined", "outlined", "translation"),
    ("UNDO", "UndoOutlined", "outlined", "undo"),
    ("REDO", "RedoOutlined", "outlined", "redo"),
    ("HISTORY", "HistoryOutlined", "outlined", "history"),
    ("BAR_CHART", "BarChartOutlined", "outlined", "bar-chart"),
    ("LINE_CHART", "LineChartOutlined", "outlined", "line-chart"),
    ("PIE_CHART", "PieChartOutlined", "outlined", "pie-chart"),
    ("AREA_CHART", "AreaChartOutlined", "outlined", "area-chart"),
    ("SLIDERS", "SlidersOutlined", "outlined", "sliders"),
    ("CONTROL", "ControlOutlined", "outlined", "control"),
    ("TOOL", "ToolOutlined", "outlined", "tool"),
    ("EXPERIMENT", "ExperimentOutlined", "outlined", "experiment"),
    ("WARNING", "WarningOutlined", "outlined", "warning"),
    ("LIKE", "LikeOutlined", "outlined", "like"),
    ("DISLIKE", "DislikeOutlined", "outlined", "dislike"),
    ("BOOK", "BookOutlined", "outlined", "book"),
    ("FLAG", "FlagOutlined", "outlined", "flag"),
    ("PUSHPIN", "PushpinOutlined", "outlined", "pushpin"),
    ("WIFI", "WifiOutlined", "outlined", "wifi"),
    ("POWEROFF", "PoweroffOutlined", "outlined", "poweroff"),
    ("LOGIN", "LoginOutlined", "outlined", "login"),
    ("LOGOUT", "LogoutOutlined", "outlined", "logout"),
]

FILLED_SPECS: list[tuple[str, str, str, str]] = [
    ("CARET_DOWN", "CaretDownFilled", "filled", "caret-down"),
    ("CARET_UP", "CaretUpFilled", "filled", "caret-up"),
    ("CARET_RIGHT", "CaretRightFilled", "filled", "caret-right"),
    ("CARET_LEFT", "CaretLeftFilled", "filled", "caret-left"),
    ("CLOSE_CIRCLE_FILLED", "CloseCircleFilled", "filled", "close-circle"),
    ("CLOSE_SQUARE_FILLED", "CloseSquareFilled", "filled", "close-square"),
    ("CHECK_CIRCLE_FILLED", "CheckCircleFilled", "filled", "check-circle"),
    ("INFO_CIRCLE_FILLED", "InfoCircleFilled", "filled", "info-circle"),
    ("EXCLAMATION_CIRCLE_FILLED", "ExclamationCircleFilled", "filled", "exclamation-circle"),
    ("QUESTION_CIRCLE_FILLED", "QuestionCircleFilled", "filled", "question-circle"),
    ("STAR_FILLED", "StarFilled", "filled", "star"),
    ("HEART_FILLED", "HeartFilled", "filled", "heart"),
    ("SMILE_FILLED", "SmileFilled", "filled", "smile"),
    ("WARNING_FILLED", "WarningFilled", "filled", "warning"),
    ("THUNDERBOLT_FILLED", "ThunderboltFilled", "filled", "thunderbolt"),
    ("BELL_FILLED", "BellFilled", "filled", "bell"),
    ("HOME_FILLED", "HomeFilled", "filled", "home"),
    ("SETTING_FILLED", "SettingFilled", "filled", "setting"),
    ("LOCK_FILLED", "LockFilled", "filled", "lock"),
    ("FOLDER_FILLED", "FolderFilled", "filled", "folder"),
    ("FIRE_FILLED", "FireFilled", "filled", "fire"),
    ("CROWN_FILLED", "CrownFilled", "filled", "crown"),
    ("LIKE_FILLED", "LikeFilled", "filled", "like"),
    ("FLAG_FILLED", "FlagFilled", "filled", "flag"),
    ("BULB_FILLED", "BulbFilled", "filled", "bulb"),
    ("CLOUD_FILLED", "CloudFilled", "filled", "cloud"),
    ("BUG_FILLED", "BugFilled", "filled", "bug"),
    ("GITHUB_FILLED", "GithubFilled", "filled", "github"),
    ("APPLE_FILLED", "AppleFilled", "filled", "apple"),
    ("WINDOWS_FILLED", "WindowsFilled", "filled", "windows"),
    ("CHROME_FILLED", "ChromeFilled", "filled", "chrome"),
    ("WECHAT_FILLED", "WechatFilled", "filled", "wechat"),
    ("ALIPAY_CIRCLE_FILLED", "AlipayCircleFilled", "filled", "alipay-circle"),
    ("CHECK_SQUARE_FILLED", "CheckSquareFilled", "filled", "check-square"),
    ("PLUS_CIRCLE_FILLED", "PlusCircleFilled", "filled", "plus-circle"),
    ("MINUS_CIRCLE_FILLED", "MinusCircleFilled", "filled", "minus-circle"),
]


TWO_TONE_SPECS: list[tuple[str, str, str, str, str, str]] = [
    ("EYE_TWO_TONE", "EyeTwoTone", "twotone", "eye", "#E6F4FF", "#1677FF"),
    ("SMILE_TWO_TONE", "SmileTwoTone", "twotone", "smile", "#E6F4FF", "#1677FF"),
    ("HEART_TWO_TONE", "HeartTwoTone", "twotone", "heart", "#FFF0F6", "#EB2F96"),
    ("CHECK_CIRCLE_TWO_TONE", "CheckCircleTwoTone", "twotone", "check-circle", "#F6FFED", "#52C41A"),
]

# Non-core icons required by internal widget chrome even when `full-icons` is disabled.
WIDGET_CHROME_ICONS: set[str] = {
    # Outlined chrome
    "CALENDAR",
    "CHECK_CIRCLE",
    "CLOSE_CIRCLE",
    "DOUBLE_LEFT",
    "DOUBLE_RIGHT",
    "DOWNLOAD",
    "ELLIPSIS",
    "EXCLAMATION_CIRCLE",
    "EYE",
    "EYE_INVISIBLE",
    "FOLDER",
    "HOLDER_ICON",
    "INFO_CIRCLE",
    "LOADING",
    "MENU",
    "MINUS_CIRCLE",
    "MORE",
    "PICTURE",
    "QUESTION_CIRCLE",
    "RELOAD",
    "ROTATE_LEFT",
    "ROTATE_RIGHT",
    "SWAP",
    "SWAP_RIGHT",
    "UNDO",
    "VERTICAL_ALIGN_TOP",
    "ZOOM_IN",
    "ZOOM_OUT",
    # Filled chrome
    "CARET_RIGHT",
    "CHECK_CIRCLE_FILLED",
    "EXCLAMATION_CIRCLE_FILLED",
    "INFO_CIRCLE_FILLED",
    "STAR_FILLED",
    "WARNING_FILLED",
}


def load_core_icon_names() -> set[str]:
    if not CORE_ICONS_RS.exists():
        return set()
    txt = CORE_ICONS_RS.read_text(encoding="utf-8")
    return set(re.findall(r"^pub static ([A-Z0-9_]+):\s*Icon\b", txt, flags=re.M))


def extract_twotone_svg(svg_path: Path, secondary_hex: str, primary_hex: str) -> str:
    raw = svg_path.read_text(encoding="utf-8")
    raw = re.sub(r"<\?xml[^>]*\?>", "", raw).strip()
    raw = re.sub(r"<!--.*?-->", "", raw, flags=re.S).strip()
    raw = raw.replace('fill="#D9D9D9"', f'fill="{secondary_hex}"')
    raw = raw.replace('fill="#E6E6E6"', f'fill="{secondary_hex}"')
    raw = raw.replace('fill="#333"', f'fill="{primary_hex}"')
    raw = re.sub(r"<path(?=\s+d=)", f'<path fill="{primary_hex}"', raw)
    return re.sub(r"\s+", " ", raw).replace("> <", "><")


def rust_raw_str(s: str) -> str:
    hashes = "#"
    while f'"{hashes}' in s:
        hashes += "#"
    return f'r{hashes}"{s}"{hashes}'


def extract_icon_svg(svg_path: Path) -> tuple[float, str]:
    raw = svg_path.read_text(encoding="utf-8")
    raw = re.sub(r"<\?xml[^>]*\?>", "", raw).strip()
    raw = re.sub(r"<!--.*?-->", "", raw, flags=re.S).strip()
    vb_match = re.search(r'viewBox="([^"]+)"', raw)
    vb = vb_match.group(1).strip() if vb_match else "0 0 1024 1024"
    # Extract inner elements inside <svg ...>...</svg>
    inner_match = re.search(r"<svg[^>]*>(.*)</svg>", raw, flags=re.S)
    inner = inner_match.group(1).strip() if inner_match else raw
    # Strip hardcoded fills (e.g. fill="#333" in more.svg) just like @ant-design/icons-svg build
    inner = re.sub(r'\s+fill="(?!none")[^"]*"', "", inner)
    inner = re.sub(r"\s+", " ", inner).replace("> <", "><")
    if vb == "0 0 1024 1024":
        return 1024.0, inner
    # Non-standard viewBox (e.g. "64 64 896 896"): wrap in <svg viewBox="...">
    return 0.0, f'<svg viewBox="{vb}">{inner}</svg>'


def write_or_check(out_path: Path, content: str, check: bool, label: str) -> bool:
    if check:
        if not out_path.exists():
            print(f"OUT OF SYNC (missing): {out_path.relative_to(ROOT)}", file=sys.stderr)
            return False
        existing = out_path.read_text(encoding="utf-8")
        if existing != content:
            print(f"OUT OF SYNC (differs): {out_path.relative_to(ROOT)}", file=sys.stderr)
            return False
        print(f"OK {out_path.relative_to(ROOT)} ({label})")
        return True
    out_path.write_text(content, encoding="utf-8")
    print(f"Wrote {out_path.relative_to(ROOT)} ({label})")
    return True


def write_icon_module(
    out_path: Path,
    header_doc: str,
    specs: list[tuple[str, str, str, str]],
    two_tone_specs: list[tuple[str, str, str, str, str, str]] | None = None,
    core_names: set[str] | None = None,
    check: bool = False,
) -> bool:
    core = core_names or set()
    lines = [
        f"//! {header_doc}",
        "//!",
        "//! Auto-generated from `.ref/ant-design-icons/packages/icons-svg/svg/` via `tools/sync_antd_assets.py`.",
        "",
        "use rune::Icon;",
        "",
    ]

    reexported_core = sorted(const_name for const_name, _, _, _ in specs if const_name in core)
    if reexported_core:
        if len(reexported_core) <= 4:
            lines.append(f"pub use antd_primitives::core_icons::{{{', '.join(reexported_core)}}};")
        else:
            lines.append("pub use antd_primitives::core_icons::{")
            lines.append(f"    {', '.join(reexported_core)},")
            lines.append("};")

    def format_mono(const_name: str, theme_dir: str, stem: str) -> str:
        svg_file = REF_ICONS / theme_dir / f"{stem}.svg"
        if not svg_file.exists():
            raise FileNotFoundError(f"Missing official Ant Design icon SVG: {svg_file}")
        view, body = extract_icon_svg(svg_file)
        icon_id = f"antd-{theme_dir}-{stem}"
        return f"pub static {const_name}: Icon = Icon {{ name: {rust_raw_str(icon_id)}, view: {view:.1f}, body: {rust_raw_str(body)} }};"

    chrome_specs = [s for s in specs if s[0] not in core and s[0] in WIDGET_CHROME_ICONS]
    catalog_specs = [s for s in specs if s[0] not in core and s[0] not in WIDGET_CHROME_ICONS]

    for const_name, _, theme_dir, stem in chrome_specs:
        lines.append(format_mono(const_name, theme_dir, stem))

    lines.append("")
    lines.append('#[cfg(feature = "full-icons")]')
    lines.append("mod full_catalog {")
    lines.append("    use super::*;")
    lines.append("")
    for const_name, _, theme_dir, stem in catalog_specs:
        lines.append(f"    {format_mono(const_name, theme_dir, stem)}")
    if two_tone_specs:
        for const_name, _, theme_dir, stem, secondary_hex, primary_hex in two_tone_specs:
            svg_file = REF_ICONS / theme_dir / f"{stem}.svg"
            if not svg_file.exists():
                raise FileNotFoundError(f"Missing official Ant Design icon SVG: {svg_file}")
            svg_str = extract_twotone_svg(svg_file, secondary_hex, primary_hex)
            icon_id = f"antd-{theme_dir}-{stem}"
            lines.append(
                f"    pub static {const_name}: Icon = Icon::svg({rust_raw_str(icon_id)}, {rust_raw_str(svg_str)});"
            )
    lines.append("")
    lines.append("    pub const LIST: &[(&str, &Icon)] = &[")
    for const_name, display_name, _, _ in specs:
        lines.append(f'        ("{display_name}", &{const_name}),')
    lines.append("    ];")
    lines.append("}")
    lines.append('#[cfg(feature = "full-icons")]')
    lines.append("pub use full_catalog::*;")
    lines.append("")

    content = "\n".join(lines)
    return write_or_check(out_path, content, check, f"{len(specs)} icons")


def jsx_to_svg(jsx_svg: str, replacements: dict[str, str] | None = None) -> str:
    s = jsx_svg
    # Remove <title>{...}</title> or <title>...</title>
    s = re.sub(r"<title>.*?</title>", "", s, flags=re.S)
    if replacements:
        for k, v in replacements.items():
            s = s.replace("{" + k + "}", f'"{v}"')
    # Convert JSX camelCase SVG attributes to standard SVG hyphenated names
    attr_map = {
        "fillRule=": "fill-rule=",
        "fillOpacity=": "fill-opacity=",
        "strokeWidth=": "stroke-width=",
        "strokeLinecap=": "stroke-linecap=",
        "strokeLinejoin=": "stroke-linejoin=",
        "strokeMiterlimit=": "stroke-miterlimit=",
        "strokeOpacity=": "stroke-opacity=",
        "strokeDasharray=": "stroke-dasharray=",
        "strokeDashoffset=": "stroke-dashoffset=",
        "stopColor=": "stop-color=",
        "stopOpacity=": "stop-opacity=",
        "clipPath=": "clip-path=",
        "clipRule=": "clip-rule=",
        "xlinkHref=": "xlink:href=",
        "className=": "class=",
    }
    for old, new in attr_map.items():
        s = s.replace(old, new)
    # Ensure xmlns and viewBox on root <svg ...>
    m = re.match(r"<svg([^>]*)>", s)
    if m:
        attrs = m.group(1)
        if "xmlns=" not in attrs:
            attrs += ' xmlns="http://www.w3.org/2000/svg"'
        if "viewBox=" not in attrs:
            wm = re.search(r'width="(\d+(?:\.\d+)?)"', attrs)
            hm = re.search(r'height="(\d+(?:\.\d+)?)"', attrs)
            if wm and hm:
                attrs += f' viewBox="0 0 {wm.group(1)} {hm.group(1)}"'
        s = f"<svg{attrs}>" + s[m.end():]
    s = re.sub(r"\s+", " ", s).replace("> <", "><").strip()
    # Validate XML parses cleanly
    ET.fromstring(s)
    return s


def extract_tsx_svg(tsx_path: Path, replacements: dict[str, str] | None = None) -> str:
    text = tsx_path.read_text(encoding="utf-8")
    m = re.search(r"(<svg\b.*</svg>)", text, flags=re.S)
    if not m:
        raise ValueError(f"Could not find <svg> in {tsx_path}")
    return jsx_to_svg(m.group(1), replacements)


def blend_rgba(fg_rgb: tuple[int, int, int], alpha: float, bg_rgb: tuple[int, int, int]) -> str:
    r = round(fg_rgb[0] * alpha + bg_rgb[0] * (1.0 - alpha))
    g = round(fg_rgb[1] * alpha + bg_rgb[1] * (1.0 - alpha))
    b = round(fg_rgb[2] * alpha + bg_rgb[2] * (1.0 - alpha))
    return f"#{r:02X}{g:02X}{b:02X}"


def sync_illustrations(check: bool = False) -> bool:
    if not check:
        CRATE_SVG_DIR.mkdir(parents=True, exist_ok=True)
    ok = True

    # 1. Official Ant Design brand logo SVG
    logo_path = CRATE_SVG_DIR / "ant-logo.svg"
    if check:
        if not logo_path.exists():
            print(f"OUT OF SYNC (missing): {logo_path.relative_to(ROOT)}", file=sys.stderr)
            ok = False
        else:
            ET.fromstring(logo_path.read_text(encoding="utf-8"))
            print(f"OK {logo_path.relative_to(ROOT)}")
    else:
        req = urllib.request.Request(ANT_LOGO_URL, headers={"User-Agent": "antd-rune-sync/1.0"})
        logo_raw = urllib.request.urlopen(req, timeout=15).read().decode("utf-8")
        logo_clean = re.sub(r"<\?xml[^>]*\?>", "", logo_raw).strip()
        logo_clean = re.sub(r"<!--.*?-->", "", logo_clean, flags=re.S).strip()
        logo_clean = re.sub(r"<title>.*?</title>", "", logo_clean, flags=re.S)
        logo_clean = re.sub(r"<desc>.*?</desc>", "", logo_clean, flags=re.S)
        ET.fromstring(logo_clean)
        logo_path.write_text(logo_clean, encoding="utf-8")
        print(f"Synced official logo -> crates/antd-widgets/assets/svg/ant-logo.svg ({len(logo_clean)} bytes)")

    # 2. Official Empty (Default + Simple, Light & Dark) from .ref/ant-design/components/empty/
    # Light: container=#FFFFFF, fill=rgba(0,0,0,0.15), fillSecondary=0.06, fillTertiary=0.04, fillQuaternary=0.02, textQuaternary=0.25
    empty_light = {
        "panelBgColor": blend_rgba((0, 0, 0), 0.04, (255, 255, 255)),
        "borderColor": blend_rgba((0, 0, 0), 0.25, (255, 255, 255)),
        "detailColor": blend_rgba((0, 0, 0), 0.15, (255, 255, 255)),
        "shadowColor": blend_rgba((0, 0, 0), 0.06, (255, 255, 255)),
        "iconColor": "#FFFFFF",
        "contentColor": blend_rgba((0, 0, 0), 0.02, (255, 255, 255)),
    }
    simple_light = {
        "borderColor": blend_rgba((0, 0, 0), 0.15, (255, 255, 255)),
        "shadowColor": blend_rgba((0, 0, 0), 0.04, (255, 255, 255)),
        "contentColor": blend_rgba((0, 0, 0), 0.02, (255, 255, 255)),
    }
    # Dark: container=#141414, fill=rgba(255,255,255,0.18), fillSecondary=0.12, fillTertiary=0.08, fillQuaternary=0.04, textQuaternary=0.25
    empty_dark = {
        "panelBgColor": blend_rgba((255, 255, 255), 0.08, (20, 20, 20)),
        "borderColor": blend_rgba((255, 255, 255), 0.25, (20, 20, 20)),
        "detailColor": blend_rgba((255, 255, 255), 0.18, (20, 20, 20)),
        "shadowColor": blend_rgba((255, 255, 255), 0.12, (20, 20, 20)),
        "iconColor": "#141414",
        "contentColor": blend_rgba((255, 255, 255), 0.04, (20, 20, 20)),
    }
    simple_dark = {
        "borderColor": blend_rgba((255, 255, 255), 0.18, (20, 20, 20)),
        "shadowColor": blend_rgba((255, 255, 255), 0.08, (20, 20, 20)),
        "contentColor": blend_rgba((255, 255, 255), 0.04, (20, 20, 20)),
    }

    for out_name, tsx_sub, palette in [
        ("empty-default-light.svg", "empty.tsx", empty_light),
        ("empty-default-dark.svg", "empty.tsx", empty_dark),
        ("empty-simple-light.svg", "simple.tsx", simple_light),
        ("empty-simple-dark.svg", "simple.tsx", simple_dark),
    ]:
        svg_str = extract_tsx_svg(REF_ANTD / "components" / "empty" / tsx_sub, palette)
        ok &= write_or_check(CRATE_SVG_DIR / out_name, svg_str, check, f"{len(svg_str)} bytes")

    # 3. Official Result 403 / 404 / 500 illustrations
    for out_name, tsx_name in [
        ("result-403.svg", "unauthorized.tsx"),
        ("result-404.svg", "noFound.tsx"),
        ("result-500.svg", "serverError.tsx"),
    ]:
        svg_str = extract_tsx_svg(REF_ANTD / "components" / "result" / tsx_name)
        ok &= write_or_check(CRATE_SVG_DIR / out_name, svg_str, check, f"{len(svg_str)} bytes")
    return ok


def parse_gallery_slugs() -> list[str]:
    slugs: list[str] = []
    for p in [
        ROOT / "examples" / "antd-gallery" / "src" / "catalog.rs",
        ROOT / "examples" / "antd-gallery" / "src" / "catalog_more.rs",
    ]:
        txt = p.read_text(encoding="utf-8")
        slugs.extend(re.findall(r'slug:\s*"([^"]+)"', txt))
    return slugs


def _load_outline_fonts() -> dict[str, tuple[object, dict[int, str], object, dict[str, tuple[int, int]], float]] | None:
    """Loads system TTF/TTC fonts via fontTools so <text> in official SVGs becomes crisp <path>."""
    try:
        from fontTools.ttLib import TTFont
    except ImportError:
        return None
    win_fonts = Path(os.environ.get("WINDIR", r"C:\Windows")) / "Fonts"
    candidates = {
        "regular": (win_fonts / "segoeui.ttf", None),
        "bold": (win_fonts / "segoeuib.ttf", None),
        "cjk": (win_fonts / "msyh.ttc", 0),
        "cjk_bold": (win_fonts / "msyhbd.ttc", 0),
    }
    loaded: dict[str, tuple[object, dict[int, str], object, dict[str, tuple[int, int]], float]] = {}
    for key, (path, font_idx) in candidates.items():
        if not path.exists():
            continue
        tt = TTFont(str(path), fontNumber=font_idx) if font_idx is not None else TTFont(str(path))
        cmap = tt.getBestCmap() or {}
        gset = tt.getGlyphSet()
        hmtx = tt["hmtx"].metrics
        upm = float(tt["head"].unitsPerEm)
        loaded[key] = (tt, cmap, gset, hmtx, upm)
    return loaded if loaded else None


def _parse_num(val: str | None, default: float = 0.0) -> float:
    if not val:
        return default
    m = re.match(r"[-+]?\d*\.?\d+", val.strip())
    return float(m.group(0)) if m else default


def _is_bold_weight(weight: str | None, family: str | None) -> bool:
    if weight:
        w = weight.strip().lower()
        if w in ("bold", "bolder", "500", "600", "700", "800", "900", "medium", "semibold"):
            return True
    if family and any(tok in family.lower() for tok in ("medium", "semibold", "bold")):
        return True
    return False


def outline_svg_text(svg_text: str, fonts: dict | None) -> str:
    """Converts <text>/<tspan> elements to vector <path> so resvg renders them identically without a font DB."""
    if not fonts or "<text" not in svg_text:
        return svg_text
    from fontTools.pens.svgPathPen import SVGPathPen

    SVG_NS = "http://www.w3.org/2000/svg"
    XLINK_NS = "http://www.w3.org/1999/xlink"
    ET.register_namespace("", SVG_NS)
    ET.register_namespace("xlink", XLINK_NS)

    root = ET.fromstring(svg_text)

    def tag_local(tag: str) -> str:
        return tag.split("}", 1)[-1] if "}" in tag else tag

    def make_tag(name: str) -> str:
        return f"{{{SVG_NS}}}{name}" if root.tag.startswith("{") else name

    def pick_glyph(ch: str, bold: bool):
        cp = ord(ch)
        order = (["bold", "regular", "cjk_bold", "cjk"] if bold else ["regular", "cjk", "bold", "cjk_bold"])
        if cp > 0x2E7F:
            order = (["cjk_bold", "cjk", "bold", "regular"] if bold else ["cjk", "cjk_bold", "regular", "bold"])
        for k in order:
            entry = fonts.get(k)
            if entry and cp in entry[1]:
                return entry, entry[1][cp]
        return None, None

    def render_run(run_text: str, x: float, y: float, size: float, bold: bool, anchor: str, letter_sp: float) -> list[ET.Element]:
        if not run_text:
            return []
        glyphs = []
        total_w = 0.0
        for idx, ch in enumerate(run_text):
            entry, gname = pick_glyph(ch, bold)
            if not entry or not gname:
                total_w += size * 0.45
                glyphs.append((None, None, size * 0.45))
                continue
            _, _, gset, hmtx, upm = entry
            scale = size / upm
            adv = hmtx.get(gname, (int(upm * 0.5), 0))[0] * scale
            if idx + 1 < len(run_text):
                adv += letter_sp
            total_w += adv
            glyphs.append((entry, gname, adv))

        start_x = x
        if anchor == "middle":
            start_x = x - total_w * 0.5
        elif anchor == "end":
            start_x = x - total_w

        out: list[ET.Element] = []
        cur_x = start_x
        for entry, gname, adv in glyphs:
            if entry and gname:
                _, _, gset, _, upm = entry
                scale = size / upm
                pen = SVGPathPen(gset)
                gset[gname].draw(pen)
                d = pen.getCommands()
                if d:
                    p = ET.Element(make_tag("path"))
                    p.set("d", d)
                    p.set("transform", f"translate({cur_x:.3f},{y:.3f}) scale({scale:.6f},{-scale:.6f})")
                    out.append(p)
            cur_x += adv
        return out

    font_attrs = {"font-family", "font-size", "font-weight", "font-style", "line-spacing", "letter-spacing", "text-anchor"}

    def walk(parent: ET.Element, inherited: dict[str, str]) -> None:
        for idx, child in enumerate(list(parent)):
            local = tag_local(child.tag)
            cur = dict(inherited)
            for k in ("font-family", "font-size", "font-weight", "text-anchor", "letter-spacing", "fill", "fill-opacity"):
                if k in child.attrib:
                    cur[k] = child.attrib[k]

            if local == "text":
                g = ET.Element(make_tag("g"))
                for ak, av in child.attrib.items():
                    if ak not in font_attrs:
                        g.set(ak, av)
                # Ensure a visible fill if none inherited (or inherited fill="none" from root)
                eff_fill = cur.get("fill")
                if not eff_fill or eff_fill == "none":
                    g.set("fill", "#000000")

                base_x = _parse_num(child.attrib.get("x"), 0.0)
                base_y = _parse_num(child.attrib.get("y"), 0.0)
                base_size = _parse_num(cur.get("font-size"), 14.0)
                base_bold = _is_bold_weight(cur.get("font-weight"), cur.get("font-family"))
                base_anchor = cur.get("text-anchor", "start").strip().lower()
                base_ls = _parse_num(cur.get("letter-spacing"), 0.0)

                if child.text and child.text.strip():
                    for p in render_run(child.text, base_x, base_y, base_size, base_bold, base_anchor, base_ls):
                        g.append(p)

                for sub in child:
                    if tag_local(sub.tag) != "tspan":
                        continue
                    txt = sub.text or ""
                    if not txt.strip():
                        continue
                    tx = _parse_num(sub.attrib.get("x"), base_x) + _parse_num(sub.attrib.get("dx"), 0.0)
                    ty = _parse_num(sub.attrib.get("y"), base_y) + _parse_num(sub.attrib.get("dy"), 0.0)
                    tsize = _parse_num(sub.attrib.get("font-size"), base_size)
                    tbold = _is_bold_weight(sub.attrib.get("font-weight", cur.get("font-weight")), sub.attrib.get("font-family", cur.get("font-family")))
                    tanchor = sub.attrib.get("text-anchor", base_anchor).strip().lower()
                    tls = _parse_num(sub.attrib.get("letter-spacing"), base_ls)
                    sub_paths = render_run(txt, tx, ty, tsize, tbold, tanchor, tls)
                    if sub.attrib.get("fill") or sub.attrib.get("fill-opacity"):
                        sg = ET.Element(make_tag("g"))
                        if "fill" in sub.attrib:
                            sg.set("fill", sub.attrib["fill"])
                        if "fill-opacity" in sub.attrib:
                            sg.set("fill-opacity", sub.attrib["fill-opacity"])
                        for p in sub_paths:
                            sg.append(p)
                        g.append(sg)
                    else:
                        for p in sub_paths:
                            g.append(p)

                parent.remove(child)
                parent.insert(idx, g)
            else:
                walk(child, cur)

    walk(root, {})
    return ET.tostring(root, encoding="unicode")


def fetch_and_clean_svg(url: str) -> str:
    req = urllib.request.Request(url, headers={"User-Agent": "antd-rune-sync/1.0"})
    raw = urllib.request.urlopen(req, timeout=20).read().decode("utf-8")
    clean = re.sub(r"<\?xml[^>]*\?>", "", raw).strip()
    clean = re.sub(r"<!--.*?-->", "", clean, flags=re.S).strip()
    clean = re.sub(r"<title>.*?</title>", "", clean, flags=re.S)
    clean = re.sub(r"<desc>.*?</desc>", "", clean, flags=re.S)
    ET.fromstring(clean)
    return clean


def sync_overview_covers() -> None:
    light_dir = GALLERY_COVERS_DIR / "light"
    dark_dir = GALLERY_COVERS_DIR / "dark"
    light_dir.mkdir(parents=True, exist_ok=True)
    dark_dir.mkdir(parents=True, exist_ok=True)

    # Map every antd component folder -> (cover, coverDark)
    cover_urls: dict[str, tuple[str, str]] = {}
    for md_path in sorted(glob.glob(str(REF_ANTD / "components" / "*" / "index.zh-CN.md"))):
        slug = Path(md_path).parent.name
        txt = Path(md_path).read_text(encoding="utf-8")
        m1 = re.search(r"^cover:\s*(\S+)", txt, re.M)
        m2 = re.search(r"^coverDark:\s*(\S+)", txt, re.M)
        if m1:
            cover_urls[slug] = (m1.group(1), m2.group(1) if m2 else m1.group(1))

    # Resolve all 71 gallery slugs
    slugs = parse_gallery_slugs()
    aliases = {
        "listy": "list",
        "qrcode": "qr-code",
    }

    jobs: list[tuple[str, str, str, Path]] = []
    resolved_slugs: list[str] = []
    for slug in slugs:
        ref_slug = aliases.get(slug, slug)
        if ref_slug not in cover_urls:
            print(f"WARNING: No official cover found for slug '{slug}' (tried '{ref_slug}')", file=sys.stderr)
            continue
        resolved_slugs.append(slug)
        u_light, u_dark = cover_urls[ref_slug]
        p_light = light_dir / f"{slug}.svg"
        p_dark = dark_dir / f"{slug}.svg"
        if not p_light.exists():
            jobs.append((slug, "light", u_light, p_light))
        if not p_dark.exists():
            jobs.append((slug, "dark", u_dark, p_dark))

    if jobs:
        print(f"Downloading {len(jobs)} official Ant Design overview cover SVGs...")
        failed: list[str] = []

        def worker(job: tuple[str, str, str, Path]) -> tuple[str, str, str | None]:
            slug, mode, url, dest = job
            try:
                svg = fetch_and_clean_svg(url)
                dest.write_text(svg, encoding="utf-8")
                return slug, mode, None
            except Exception as exc:  # noqa: BLE001
                return slug, mode, str(exc)

        with concurrent.futures.ThreadPoolExecutor(max_workers=12) as pool:
            for slug, mode, err in pool.map(worker, jobs):
                if err:
                    failed.append(f"{slug}/{mode}: {err}")
        if failed:
            print("Failed downloads:", "\n".join(failed), file=sys.stderr)

    # Outline any <text> elements in official covers to vector <path> for resvg fidelity
    fonts = _load_outline_fonts()
    if fonts:
        outlined_count = 0
        for svg_path in sorted(list(light_dir.glob("*.svg")) + list(dark_dir.glob("*.svg"))):
            src = svg_path.read_text(encoding="utf-8")
            if "<text" in src:
                converted = outline_svg_text(src, fonts)
                ET.fromstring(converted)
                svg_path.write_text(converted, encoding="utf-8")
                outlined_count += 1
        if outlined_count:
            print(f"Outlined <text> -> <path> in {outlined_count} official cover SVGs")

    # Generate examples/antd-gallery/src/official_covers.rs
    valid_slugs = [
        slug for slug in resolved_slugs
        if (light_dir / f"{slug}.svg").exists() and (dark_dir / f"{slug}.svg").exists()
    ]
    lines = [
        "//! Official Ant Design v6 Light & Dark component overview SVG covers.",
        "//!",
        "//! Auto-generated from `.ref/ant-design/components/*/index.zh-CN.md` via `tools/sync_antd_assets.py`.",
        "",
        "use rune::Icon;",
        "",
    ]
    for slug in valid_slugs:
        ident = slug.upper().replace("-", "_")
        lines.append(
            f'static LIGHT_{ident}: Icon = Icon::svg("cover-light-{slug}", include_str!("../assets/covers/light/{slug}.svg"));'
        )
        lines.append(
            f'static DARK_{ident}: Icon = Icon::svg("cover-dark-{slug}", include_str!("../assets/covers/dark/{slug}.svg"));'
        )
    lines.append("")
    lines.append("/// Returns the official Ant Design overview cover SVG for `slug` in light or dark theme.")
    lines.append("pub fn official_cover(slug: &str, dark: bool) -> Option<&'static Icon> {")
    lines.append("    match slug {")
    for slug in valid_slugs:
        ident = slug.upper().replace("-", "_")
        lines.append(f'        "{slug}" => Some(if dark {{ &DARK_{ident} }} else {{ &LIGHT_{ident} }}),')
    lines.append("        _ => None,")
    lines.append("    }")
    lines.append("}")
    lines.append("")
    GALLERY_COVERS_RS.write_text("\n".join(lines), encoding="utf-8")
    print(f"Wrote {GALLERY_COVERS_RS.relative_to(ROOT)} ({len(valid_slugs)}/{len(slugs)} Light+Dark official covers)")


def main() -> None:
    args = sys.argv[1:]
    check = "--check" in args
    icons_only = "--icons-only" in args
    if not REF_ANTD.exists() or not REF_ICONS.exists():
        sys.exit("ERROR: .ref/ant-design or .ref/ant-design-icons missing. Run git clone first.")
    if not check:
        ICONS_DIR.mkdir(parents=True, exist_ok=True)
    core_names = load_core_icon_names()
    ok = True
    ok &= write_icon_module(
        ICONS_DIR / "outlined.rs",
        "Official Ant Design Outlined SVG icons (`@ant-design/icons-svg`).",
        OUTLINED_SPECS,
        core_names=core_names,
        check=check,
    )
    ok &= write_icon_module(
        ICONS_DIR / "filled.rs",
        "Official Ant Design Filled SVG icons (`@ant-design/icons-svg`).",
        FILLED_SPECS,
        TWO_TONE_SPECS,
        core_names=core_names,
        check=check,
    )
    if not icons_only:
        ok &= sync_illustrations(check=check)
        if not check:
            sync_overview_covers()
    if check and not ok:
        sys.exit(1)


if __name__ == "__main__":
    main()
