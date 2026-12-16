"""Bootstrap documentation checks. No third-party dependencies."""
from collections import Counter
from pathlib import Path
import re
import sys
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
DOCS = ROOT / "docs"
ES = DOCS / "es"
ID = re.compile(r"\b(?:MVP-F\d{2}|RF-\d{2}-\d{3}|RNF-\d{2}|BR-\d{2}|AC-\d{2}|BEH-\d{2}-\d{3}|BDD-\d{2}-\d{3}-\d{2}|(?:ADR|MVP|PRD|SAD|BSD|ENG|DBD|TDD-SPEC|TSD|ICD|RTM|IMP)-\d{3})\b")
VERSION = re.compile(r"^(?:Version|Versión):\s*(\d+\.\d+\.\d+)", re.M)
LINK = re.compile(r"!?\[[^\]\n]*\]\(([^)\n]+)\)")
PLACEHOLDERS = (
    "the described alternative or failure condition occurs",
    "ocurre la condición alternativa o de fallo descrita",
)
errors = []
pairs = {
    ROOT / "README.md": ES / "PROJECT-README.md",
    **{ROOT / name: ES / name for name in ("AGENTS.md", "CONTRIBUTING.md", "CHANGELOG.md")},
}
for path in DOCS.rglob("*.md"):
    if ES not in path.parents:
        pairs[path] = ES / path.relative_to(DOCS)

def check_pair(en, es):
    if not en.is_file() or not es.is_file():
        errors.append(f"Missing translation pair: {en.relative_to(ROOT)} / {es.relative_to(ROOT)}")
        return
    a, b = (p.read_text(encoding="utf-8") for p in (en, es))
    if Counter(ID.findall(a)) != Counter(ID.findall(b)):
        errors.append(f"Identifier parity: {en.relative_to(ROOT)}")
    if VERSION.findall(a) != VERSION.findall(b):
        errors.append(f"Version parity: {en.relative_to(ROOT)}")

for en, es in pairs.items():
    check_pair(en, es)
for path in ES.rglob("*.md"):
    if path not in pairs.values():
        errors.append(f"Orphan translation: {path.relative_to(ROOT)}")

for path in sorted(set(pairs) | set(pairs.values())):
    if not path.is_file():
        continue
    content = path.read_text(encoding="utf-8")
    for target in LINK.findall(content):
        uri = urlsplit(target)
        if uri.scheme or uri.netloc or not uri.path:
            continue
        destination = (path.parent / unquote(uri.path)).resolve()
        if not destination.exists():
            errors.append(f"Missing link: {path.relative_to(ROOT)} -> {target}")
    if "03-behavior" in path.parts:
        for marker in PLACEHOLDERS:
            if marker in content:
                errors.append(f"Generic Gherkin trigger: {path.relative_to(ROOT)}")

if errors:
    print("\n".join(errors), file=sys.stderr)
    sys.exit(1)
print(f"Validated {len(pairs)} EN/ES document pairs; file links and placeholder checks passed.")
