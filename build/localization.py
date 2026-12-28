#!/usr/bin/env python3
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TEMPLATE = ROOT / "data/localization/xylarblox.pot"
TRANSLATABLE_TEXT = re.compile(
    r'(?<!\w)(?:tr|translatable|tr_format!)\(\s*"((?:[^"\\]|\\.)*)"', re.DOTALL
)
CONTINUED_LINE = re.compile(r"\\\n\s*")
HEADER = r"""msgid ""
msgstr ""
"Project-Id-Version: XylarBlox\n"
"Report-Msgid-Bugs-To: https://github.com/XylarBloxHQ/XylarBlox/issues\n"
"MIME-Version: 1.0\n"
"Content-Type: text/plain; charset=UTF-8\n"
"Content-Transfer-Encoding: 8bit\n"
"""


def texts_by_source():
    texts = {}
    for path in sorted((ROOT / "src").rglob("*.rs")):
        if path.name == "localization.rs":
            source = path.read_text().split("#[cfg(test)]")[0]
        else:
            source = path.read_text()
        for match in TRANSLATABLE_TEXT.finditer(source):
            text = CONTINUED_LINE.sub("", match[1])
            files = texts.setdefault(text, [])
            name = path.relative_to(ROOT).as_posix()
            if name not in files:
                files.append(name)
    return texts


def template():
    entries = [HEADER]
    for text, files in texts_by_source().items():
        references = "".join(f"#: {name}\n" for name in files)
        entries.append(f'{references}msgid "{text}"\nmsgstr ""\n')
    return "\n".join(entries)


if "--check" in sys.argv:
    if TEMPLATE.read_text() != template():
        sys.exit("Run build/localization.py: the translation template is out of date")
else:
    TEMPLATE.write_text(template())
