#!/usr/bin/env python3
"""Turns Tabler Icons outline SVGs into the polylines of `crates/ui-egui/src/icons/tabler.rs`.

Usage: generate.py <dir with the outline *.svg files> <output .rs>

The SVGs come from the `@tabler/icons` package (MIT, Copyright (c) 2020-2026 Paweł Kuna),
`icons/outline/`. Each icon is a set of stroked paths on a 24-unit grid; the paths are flattened
to polylines here so the app draws them as vectors with no SVG reader. `ICONS` maps WordCraft's
icon names (`crates/ui-egui/src/icons.rs`) to Tabler names; a name left out keeps WordCraft's own
drawing (the icons a colour bar is drawn under, the tiny drop-down arrow, the dialog launcher).
"""
import math
import re
import sys
from pathlib import Path

VERSION = "3.52.0"

ICONS = {
    # Clipboard and font
    "paste": "clipboard", "cut": "scissors", "copy": "copy", "painter": "paint",
    "bold": "bold", "italic": "italic", "underline": "underline", "strike": "strikethrough",
    "subscript": "subscript", "superscript": "superscript", "grow": "text-increase", "shrink": "text-decrease",
    "case": "letter-case", "clear": "clear-formatting", "effects": "wand", "fontdialog": "arrow-down-right",
    # Paragraph
    "bullets": "list", "numbering": "list-numbers", "multilevel": "list-tree", "outdent": "indent-decrease", "indent": "indent-increase",
    "sort": "sort-a-z", "pilcrow": "pilcrow", "alignLeft": "align-left", "alignCenter": "align-center", "alignRight": "align-right",
    "justify": "menu-2", "textLtr": "text-direction-ltr", "textRtl": "text-direction-rtl", "lineSpacing": "line-height",
    "borders": "border-bottom",
    # Editing and styles
    "find": "search", "replace": "replace", "select": "pointer", "dictate": "microphone", "editor": "text-grammar", "spelling": "text-spellcheck",
    "styles": "typography", "stylesPane": "layout-sidebar-right",
    # Insert
    "coverPage": "file-star", "blankPage": "file", "pageBreak": "page-break", "drawTable": "table-plus", "table": "table",
    "picture": "photo", "onlinePicture": "photo-search", "shapes": "triangle-square-circle", "shapeEffects": "shadow", "icons": "icons",
    "models3d": "cube", "smartArt": "hierarchy-2", "addShape": "square-plus", "promote": "arrow-left", "demote": "arrow-right",
    "textPane": "layout-sidebar", "smartArtColors": "palette", "resetGraphic": "restore", "chart": "chart-bar",
    "changeChartType": "chart-line", "chartData": "table-options", "chartTitle": "heading", "legend": "list-details", "dataLabels": "tag",
    "screenshot": "screenshot", "video": "video", "link": "link", "bookmark": "bookmark", "crossRef": "arrows-cross",
    "comment": "message", "newComment": "message-plus", "header": "layout-navbar", "footer": "layout-bottombar", "pageNumber": "hash",
    "textBox": "text-recognition", "quickParts": "puzzle", "wordArt": "text-size", "transform": "transform", "dropCap": "letter-a",
    "signature": "signature", "dateTime": "calendar-time", "object": "box", "equation": "math", "symbol": "omega",
    # Draw
    "pen": "pencil", "pencil": "pencil", "eraser": "eraser", "thickness": "line-height", "lasso": "lasso", "inkToShape": "shape",
    "inkToMath": "math-function", "canvas": "artboard", "replay": "player-play", "addPen": "pencil-plus",
    "replayRewind": "player-track-prev", "replayPlay": "player-play", "replayPause": "player-pause", "replayForward": "player-track-next",
    # Design and layout
    "themes": "palette", "colors": "color-swatch", "fonts": "typography", "paraSpacing": "spacing-vertical", "effectsDesign": "sparkles",
    "setDefault": "check", "watermark": "droplet", "pageColor": "bucket-droplet", "pageBorders": "border-outer", "margins": "box-margin",
    "orientation": "file-orientation", "size": "dimensions", "columns": "columns", "breaks": "separator-horizontal",
    "lineNumbers": "list-numbers", "hyphenation": "separator", "position": "layout-align-middle", "wrapText": "text-wrap",
    "bringForward": "stack-pop", "sendBackward": "stack-push", "selectionPane": "layout-sidebar-right", "align": "layout-align-left",
    "group": "container", "rotate": "rotate-clockwise", "indentLeft": "indent-increase", "indentRight": "indent-decrease",
    "spaceBefore": "arrow-bar-to-up", "spaceAfter": "arrow-bar-to-down",
    # References
    "toc": "list-details", "addText": "text-plus", "updateTable": "refresh", "update": "refresh", "footnote": "superscript",
    "endnote": "file-text", "nextFootnote": "arrow-down", "showNotes": "notes", "researcher": "book", "docPrefs": "settings",
    "unlinkCitations": "unlink", "addNote": "note", "citation": "quote", "sources": "books", "bibliography": "book-2",
    "caption": "text-caption", "tableOfFigures": "list-search", "markEntry": "bookmark-plus", "index": "list-letters",
    "markCitation": "quote", "tableOfAuthorities": "gavel",
    # Mailings
    "envelope": "mail", "labels": "tags", "mailMerge": "mail-forward", "recipients": "users", "editRecipients": "user-edit",
    "mergeField": "forms", "addressBlock": "address-book", "greetingLine": "message-2", "rules": "list-check", "matchFields": "arrows-exchange",
    "highlightFields": "highlight", "preview": "eye", "next": "chevron-right", "previous": "chevron-left", "first": "chevrons-left",
    "last": "chevrons-right", "finish": "checks", "checkErrors": "alert-triangle",
    # Review
    "thesaurus": "book", "wordCount": "number-123", "readAloud": "volume", "accessibility": "accessible", "altText": "alt",
    "translate": "language", "language": "world", "deleteComment": "message-x", "prevComment": "message-chatbot",
    "nextComment": "message-forward", "showComments": "messages", "resolve": "message-check", "trackChanges": "edit",
    "markup": "eye-edit", "reviewingPane": "layout-sidebar", "accept": "check", "reject": "x", "prevChange": "arrow-up",
    "nextChange": "arrow-down", "compare": "git-compare", "combine": "arrows-join", "protect": "shield-lock", "restrict": "lock",
    "blockAuthors": "user-off", "hideInk": "eye-off",
    # View
    "readMode": "book", "printLayout": "file-text", "webLayout": "world-www", "outline": "list-tree", "draft": "file-pencil",
    "focus": "focus-2", "immersive": "book-2", "vertical": "arrows-vertical", "sideToSide": "arrows-horizontal", "ruler": "ruler-2",
    "gridlines": "grid-4x4", "navPane": "layout-sidebar", "zoom": "zoom", "zoomIn": "zoom-in", "zoomOut": "zoom-out",
    "zoom100": "zoom-reset", "onePage": "file", "multiplePages": "files", "pageWidth": "arrows-horizontal", "darkMode": "moon",
    "interfaceTheme": "contrast", "newWindow": "app-window", "arrangeAll": "layout-rows", "split": "layout-rows", "fullScreen": "maximize",
    "sideBySide": "layout-columns", "syncScroll": "arrows-up-down", "switchWindows": "switch-horizontal", "macros": "code",
    "documentTemplate": "template", "properties": "list-details", "info": "info-circle",
    # Table tools
    "insertAbove": "row-insert-top", "insertBelow": "row-insert-bottom", "insertLeft": "column-insert-left",
    "insertRight": "column-insert-right", "deleteTable": "table-minus", "merge": "arrows-join-2", "splitCells": "arrows-split-2",
    "splitTable": "table-row", "autofit": "arrow-autofit-width", "distributeRows": "layout-distribute-horizontal",
    "distributeCols": "layout-distribute-vertical", "rowHeight": "arrow-autofit-height", "colWidth": "arrow-autofit-width",
    "cellAlign": "layout-align-center", "textDirection": "text-orientation", "cellMargins": "box-padding", "repeatHeader": "table-row",
    "toText": "file-text", "formula": "math-function", "selectTable": "table-shortcut", "draw": "pencil", "borderPainter": "brush",
    # Window and common
    "save": "device-floppy", "undo": "arrow-back-up", "redo": "arrow-forward-up", "search": "search", "share": "share-2", "user": "user",
    "close": "x", "more": "dots", "pin": "pin", "plus": "plus", "minus": "minus", "check": "check",
    "chevronLeft": "chevron-left", "chevronRight": "chevron-right", "chevronUp": "chevron-up", "chevronDown": "chevron-down",
    "mediaPlay": "player-play", "mediaPause": "player-pause", "mediaStop": "player-stop", "mediaPrev": "player-skip-back",
    "mediaNext": "player-skip-forward", "pastCitation": "history", "chevronDoubleRight": "chevrons-right", "addins": "puzzle",
    "open": "folder-open", "print": "printer", "alignText": "align-box-center-middle", "crop": "crop",
    "textBoxLink": "link", "textBoxUnlink": "unlink", "folder": "folder", "file": "file", "homeFolder": "home", "saveAs": "device-floppy",
    "export": "file-export", "options": "settings", "recover": "history", "outlinePromote": "arrow-left", "outlineDemote": "arrow-right",
    "outlineTop": "arrow-bar-to-left", "outlineBody": "arrow-bar-to-right", "outlineUp": "arrow-up", "outlineDown": "arrow-down",
    "outlineExpand": "plus", "outlineCollapse": "minus", "closeOutline": "x", "help": "help",
    # Content controls
    "ccRichText": "text-size", "ccPlainText": "cursor-text", "ccPicture": "photo", "ccGallery": "category", "ccCheckBox": "checkbox",
    "ccComboBox": "selector", "ccDropDown": "select", "ccDate": "calendar", "ccRepeat": "repeat", "designMode": "tools",
}

NUMBER = re.compile(r"[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?")


class Reader:
    """Reads path data: commands, numbers, and the single-character flags of arcs."""

    def __init__(self, d):
        self.d, self.i = d, 0

    def skip(self):
        while self.i < len(self.d) and self.d[self.i] in " ,\t\r\n":
            self.i += 1

    def command(self):
        self.skip()
        if self.i < len(self.d) and self.d[self.i].isalpha():
            self.i += 1
            return self.d[self.i - 1]
        return None

    def more(self):
        self.skip()
        return self.i < len(self.d) and not self.d[self.i].isalpha()

    def number(self):
        self.skip()
        m = NUMBER.match(self.d, self.i)
        if not m:
            raise ValueError(f"number expected at {self.i} in {self.d!r}")
        self.i = m.end()
        return float(m.group())

    def flag(self):
        self.skip()
        c = self.d[self.i]
        if c not in "01":
            raise ValueError(f"flag expected at {self.i} in {self.d!r}")
        self.i += 1
        return c == "1"


def cubic(p0, p1, p2, p3, n=12):
    out = []
    for k in range(1, n + 1):
        t = k / n
        a, b, c, d = (1 - t) ** 3, 3 * (1 - t) ** 2 * t, 3 * (1 - t) * t * t, t ** 3
        out.append((a * p0[0] + b * p1[0] + c * p2[0] + d * p3[0], a * p0[1] + b * p1[1] + c * p2[1] + d * p3[1]))
    return out


def arc(p0, rx, ry, rot, large, sweep, p1):
    """An elliptical arc as points (SVG implementation notes, F.6.5)."""
    if rx == 0 or ry == 0 or p0 == p1:
        return [p1]
    rx, ry, phi = abs(rx), abs(ry), math.radians(rot)
    cp, sp = math.cos(phi), math.sin(phi)
    dx, dy = (p0[0] - p1[0]) / 2, (p0[1] - p1[1]) / 2
    x1, y1 = cp * dx + sp * dy, -sp * dx + cp * dy
    lam = x1 * x1 / (rx * rx) + y1 * y1 / (ry * ry)
    if lam > 1:
        rx, ry = rx * math.sqrt(lam), ry * math.sqrt(lam)
    num = rx * rx * ry * ry - rx * rx * y1 * y1 - ry * ry * x1 * x1
    den = rx * rx * y1 * y1 + ry * ry * x1 * x1
    co = math.sqrt(max(0.0, num / den)) * (-1 if large == sweep else 1)
    cx1, cy1 = co * rx * y1 / ry, -co * ry * x1 / rx
    cx, cy = cp * cx1 - sp * cy1 + (p0[0] + p1[0]) / 2, sp * cx1 + cp * cy1 + (p0[1] + p1[1]) / 2
    a0 = math.atan2((y1 - cy1) / ry, (x1 - cx1) / rx)
    a1 = math.atan2((-y1 - cy1) / ry, (-x1 - cx1) / rx)
    da = a1 - a0
    if sweep and da < 0:
        da += 2 * math.pi
    elif not sweep and da > 0:
        da -= 2 * math.pi
    # A step of at most 12 degrees keeps a 24-unit icon round at four times its size.
    n = max(2, math.ceil(abs(da) / math.radians(12)))
    out = []
    for k in range(1, n + 1):
        a = a0 + da * k / n
        x, y = rx * math.cos(a), ry * math.sin(a)
        out.append((cp * x - sp * y + cx, sp * x + cp * y + cy))
    out[-1] = p1
    return out


def flatten(d):
    """The subpaths of path data `d` as lists of points."""
    r, subpaths, cur = Reader(d), [], []
    pos = start = (0.0, 0.0)
    last_ctrl, last_cmd = None, ""
    cmd = r.command()
    while cmd:
        rel = cmd.islower()
        op = cmd.upper()

        def point():
            x, y = r.number(), r.number()
            return (pos[0] + x, pos[1] + y) if rel else (x, y)

        first = True
        while first or r.more():
            first = False
            if op == "M":
                if cur:
                    subpaths.append(cur)
                pos = start = point()
                cur = [pos]
                op = "L"  # further pairs are line-tos
            elif op == "L":
                pos = point()
                cur.append(pos)
            elif op == "H":
                x = r.number()
                pos = (pos[0] + x if rel else x, pos[1])
                cur.append(pos)
            elif op == "V":
                y = r.number()
                pos = (pos[0], pos[1] + y if rel else y)
                cur.append(pos)
            elif op in "CS":
                if op == "C":
                    c1 = point()
                else:
                    c1 = (2 * pos[0] - last_ctrl[0], 2 * pos[1] - last_ctrl[1]) if last_cmd in "CS" and last_ctrl else pos
                c2, end = point(), point()
                cur.extend(cubic(pos, c1, c2, end))
                pos, last_ctrl = end, c2
            elif op in "QT":
                if op == "Q":
                    q = point()
                else:
                    q = (2 * pos[0] - last_ctrl[0], 2 * pos[1] - last_ctrl[1]) if last_cmd in "QT" and last_ctrl else pos
                end = point()
                c1 = (pos[0] + 2 / 3 * (q[0] - pos[0]), pos[1] + 2 / 3 * (q[1] - pos[1]))
                c2 = (end[0] + 2 / 3 * (q[0] - end[0]), end[1] + 2 / 3 * (q[1] - end[1]))
                cur.extend(cubic(pos, c1, c2, end))
                pos, last_ctrl = end, q
            elif op == "A":
                rx, ry, rot = r.number(), r.number(), r.number()
                large, sweep = r.flag(), r.flag()
                end = point()
                cur.extend(arc(pos, rx, ry, rot, large, sweep, end))
                pos = end
            elif op == "Z":
                cur.append(start)
                pos = start
                break
            else:
                raise ValueError(f"unsupported path command {cmd!r}")
            last_cmd = op
        cmd = r.command()
    if cur:
        subpaths.append(cur)
    return subpaths


def icon_lines(svg):
    lines = []
    for tag in re.findall(r"<path\b[^>]*>", svg):
        if 'stroke="none"' in tag:
            continue  # the 24x24 bounding box
        if "stroke-width=" in tag or ("fill=" in tag and 'fill="currentColor"' not in tag):
            raise ValueError(f"a path with its own fill or stroke width: {tag}")
        # A path filled with the line colour is drawn as its outline: in the icons mapped here
        # those are dots a stroke wide, which the outline fills. An icon whose meaning is in a
        # larger filled area is not mapped.
        d = re.search(r'\bd="([^"]*)"', tag)
        for sub in flatten(d.group(1)):
            pts = []
            for x, y in sub:
                p = (round(x, 2), round(y, 2))
                if not pts or pts[-1] != p:
                    pts.append(p)
            if len(sub) > 1 and len(pts) == 1:
                pts.append(pts[0])  # a dot: a line of no length with round caps
            lines.append(pts)
    return lines


def num(v):
    s = f"{v:.2f}".rstrip("0").rstrip(".")
    return (s if s not in ("-0", "") else "0") + ("" if "." in s else ".0")


def const(name):
    """A Rust constant name for a Tabler icon name (`number-123` -> `NUMBER_123`, `2fa` -> `I_2FA`)."""
    c = name.upper().replace("-", "_")
    return c if not c[0].isdigit() else "I_" + c


def main():
    src, out = Path(sys.argv[1]), Path(sys.argv[2])
    names = sorted(set(ICONS.values()))
    w = [
        f"//! Tabler Icons {VERSION} outline icons as polylines on a 24-unit grid.",
        "//!",
        "//! Generated by `tools/tabler-icons/generate.py`; do not edit. Tabler Icons is MIT licensed,",
        "//! Copyright (c) 2020-2026 Paweł Kuna (see `tools/tabler-icons/LICENSE` and ATTRIBUTION.md).",
        "",
        "/// The strokes of one icon: each a polyline, closed when it ends where it starts.",
        "pub(super) type Strokes = &'static [&'static [[f32; 2]]];",
        "",
        "/// The Tabler drawing for the icon `name`, when it has one.",
        "pub(super) fn strokes(name: &str) -> Option<Strokes> {",
        "    Some(match name {",
    ]
    for icon, name in ICONS.items():
        w.append(f'        "{icon}" => {const(name)},')
    w += ["        _ => return None,", "    })", "}", ""]
    for name in names:
        lines = icon_lines((src / f"{name}.svg").read_text())
        w.append(f"const {const(name)}: Strokes = &[")
        for pts in lines:
            w.append("    &[" + ", ".join(f"[{num(x)}, {num(y)}]" for x, y in pts) + "],")
        w.append("];")
    out.write_text("\n".join(w) + "\n")
    print(f"{len(ICONS)} icons, {len(names)} drawings -> {out}")


if __name__ == "__main__":
    main()
