#!/usr/bin/env bash
# =============================================================================
# tools/build-pdf.sh -- build the one-pager PDF
#
# Builds one-pager/telcoin-network-quantum.pdf, the public page "Telcoin
# Network and quantum computing", from its Markdown source. Trimmed from
# tools/build-partner-pdf.sh in tn-node-deployment to this one document.
#
# The page lives in one-pager/:
#   telcoin-network-quantum.md    the source; its single "# " heading is the title
#   metadata.yaml                 subtitle, badge, version, date, contact
#   template.html                 pandoc HTML5 template: header band, body, footer
#   theme.css                     WeasyPrint paged-media stylesheet
#   telcoin-network-quantum.pdf   the generated PDF, committed
# assets/ (fonts and logos) is vendored, so the build never hits the network.
#
# pandoc turns the Markdown into HTML with the template and metadata, then
# WeasyPrint lays that HTML out as one A4 page using theme.css. The stylesheet
# is staged beside the HTML with its raster images inlined, so the PDF's bytes
# do not depend on where the repo is checked out. Scratch output (HTML preview,
# staged stylesheet, candidate PDF, PDF text, WeasyPrint log) goes to
# one-pager/build/, which is gitignored.
#
# Before rendering, the Markdown and metadata are linted, and after rendering
# the PDF and its text are checked. The build fails unless:
#   1. the PDF is exactly one page;
#   2. metadata.yaml's contact is CONTACT, the Markdown mentions it, and the
#      PDF shows it and links to it;
#   3. page 1 prints "Version <version> · <date>" from metadata.yaml;
#   4. there is no repo-relative link and no personal email address, and every
#      in-page heading link lands on a heading;
#   5. no BANNED term (below) appears in the Markdown, in metadata.yaml's
#      subtitle, badge or description, or in the PDF text;
#   6. no four-digit year appears in the Markdown or the PDF text other than
#      the year of metadata.yaml's date;
#   7. the Markdown keeps one sentence per line.
# The policy (contact, banned terms, page count) stays in this script, so no
# metadata edit can switch a check off. The committed PDF is only replaced
# when a source file changed (or with --force), so a toolchain upgrade that
# shifts bytes without changing the page does not churn the repo.
#
# Run it in the toolchain container (tools/Dockerfile), from the repo root:
#   docker build -t tn-pq-pdf-tools tools/
#   docker run --rm -u "$(id -u):$(id -g)" -e HOME=/tmp -v "$PWD:/w" -w /w \
#       tn-pq-pdf-tools bash tools/build-pdf.sh
# It needs no network access.
#
# USAGE:
#   bash tools/build-pdf.sh [--html-only] [--force]
#   bash tools/build-pdf.sh --help
# =============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "$REPO_ROOT"

usage() {
    cat <<'EOF'
Usage: bash tools/build-pdf.sh [--html-only] [--force]

Build one-pager/telcoin-network-quantum.pdf from one-pager/telcoin-network-quantum.md,
using one-pager/metadata.yaml, template.html and theme.css and the vendored assets/.

Options:
  --html-only   Lint and run pandoc only; write one-pager/build/telcoin-network-quantum.html
                (a browser preview) and stop before WeasyPrint.
  --force       Replace the committed PDF even if no source file changed since the
                commit that last wrote it (normally treated as toolchain drift).
  -h, --help    Show this help.

Requires pandoc >= 3.8, WeasyPrint >= 61, python3 and pdftotext (poppler). The
container built from tools/Dockerfile has all of them:
  docker build -t tn-pq-pdf-tools tools/
  docker run --rm -u "$(id -u):$(id -g)" -e HOME=/tmp -v "$PWD:/w" -w /w \
      tn-pq-pdf-tools bash tools/build-pdf.sh

Exit status: 0 success, 1 lint or build failure, 2 usage error.
EOF
}

_usage_error() {
    echo "error: $*" >&2
    usage >&2
    exit 2
}

HTML_ONLY=0
FORCE=0
while [[ $# -gt 0 ]]; do
    case "$1" in
        --html-only) HTML_ONLY=1 ;;
        --force)     FORCE=1 ;;
        -h|--help)   usage; exit 0 ;;
        *)           _usage_error "unknown argument: $1" ;;
    esac
    shift
done
readonly HTML_ONLY FORCE

readonly NAME="telcoin-network-quantum"
readonly DOC_DIR="one-pager"
readonly ASSETS_DIR="assets"
readonly MD="${DOC_DIR}/${NAME}.md"
readonly META="${DOC_DIR}/metadata.yaml"
readonly TEMPLATE="${DOC_DIR}/template.html"
readonly CSS="${DOC_DIR}/theme.css"
readonly BUILD_DIR="${DOC_DIR}/build"
readonly PDF="${DOC_DIR}/${NAME}.pdf"
readonly HTML="${BUILD_DIR}/${NAME}.html"
readonly PDF_NEW="${BUILD_DIR}/${NAME}.pdf"
readonly TXT="${BUILD_DIR}/${NAME}.txt"
readonly WP_LOG="${BUILD_DIR}/weasyprint.log"

# The only contact the page may carry.
readonly CONTACT="devs@telcoin.org"

# Everything that shapes the PDF. A change to any of these since the commit that
# last wrote the PDF means a rebuild is real, not toolchain drift. tools/Dockerfile
# is the toolchain itself, so it is not listed: after moving its pins, rebuild
# with --force.
declare -a SOURCES=("$MD" "$META" "$TEMPLATE" "$CSS" "$ASSETS_DIR" "tools/build-pdf.sh")

# Banned terms, matched as whole words in any case. The page is an inventory of
# what protects the network today and a plan for changing it. Each of these words
# reads as a claim the network cannot yet support ("quantum-safe", "resistant",
# "proof against"), or names an implementation detail or unit the page has no room
# to explain. Checked in the Markdown, in metadata.yaml's subtitle, badge and
# description (the description also reaches the PDF's document properties, which
# the check on the PDF text cannot see), and in the PDF text.
declare -a BANNED=(
    resistant
    resistance
    safe
    proof
    agnostic
    reth
    qubit
    qubits
)

# A four-digit year, as a Perl regex for grep -P: 19xx or 20xx standing alone,
# optionally as a decade ("2030s"). A number joined to a name by a hyphen, such
# as RSA-2048, is a parameter and does not count; write it with the hyphen.
readonly YEAR_RE='(?<![-\w])(?:19|20)\d\d(?=s?\b)'

# ---- helpers ----------------------------------------------------------------

# _meta FILE KEY: print the value of top-level KEY in a flat YAML file, without
# quotes or a trailing comment; print nothing when KEY is absent. A folded or
# literal block (KEY: >- followed by indented lines) is joined into one line.
_meta() {
    awk -v k="$2" '
        function trim(s) { gsub(/^[[:space:]]+|[[:space:]]+$/, "", s); return s }
        block && /^[[:space:]]*$/ { next }
        block && /^[[:space:]]/ { v = v (v == "" ? "" : " ") trim($0); next }
        block { exit }
        index($0, k ":") == 1 {
            v = substr($0, length(k) + 2); sub(/[[:space:]]+#.*$/, "", v); v = trim(v)
            if (v ~ /^[>|][-+]?$/) { block = 1; v = ""; next }
            if (v ~ /^".*"$/ || v ~ /^'\''.*'\''$/) v = substr(v, 2, length(v) - 2)
            print v; exit
        }
        END { if (block) print v }
    ' "$1"
}

# _version_ge A B: succeed if dotted version A >= B (missing parts count as 0).
_version_ge() {
    awk -v a="$1" -v b="$2" 'BEGIN {
        na = split(a, x, "."); nb = split(b, y, ".")
        n = (na > nb) ? na : nb
        for (i = 1; i <= n; i++) {
            xi = (i <= na) ? x[i] + 0 : 0
            yi = (i <= nb) ? y[i] + 0 : 0
            if (xi > yi) exit 0
            if (xi < yi) exit 1
        }
        exit 0
    }'
}

_tool_version() {
    case "$1" in
        pandoc)     pandoc --version 2>/dev/null | awk 'NR == 1 { print $2 }' ;;
        weasyprint) weasyprint --version 2>/dev/null | awk 'NR == 1 { print $NF }' ;;
    esac
}

_container_hint() {
    echo "  build in the toolchain container instead, from the repo root:"
    echo "    docker build -t tn-pq-pdf-tools tools/"
    echo "    docker run --rm -u \"\$(id -u):\$(id -g)\" -e HOME=/tmp -v \"\$PWD:/w\" -w /w tn-pq-pdf-tools bash tools/build-pdf.sh"
}

# _need TOOL MIN: exit 1 with a hint unless TOOL is on PATH at >= MIN.
_need() {
    local tool="$1" min="$2" ver
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "error: ${tool} not found on PATH (need ${min} or later)" >&2
        _container_hint >&2
        exit 1
    fi
    ver="$(_tool_version "$tool")"
    if [[ -z "$ver" ]] || ! _version_ge "$ver" "$min"; then
        echo "error: ${tool} ${ver:-(unknown version)} is too old (need ${min} or later)" >&2
        _container_hint >&2
        exit 1
    fi
}

# _banned_regex: the BANNED list as one extended regex, for grep -i -w -E.
_banned_regex() {
    local IFS="|"
    echo "(${BANNED[*]})"
}

# _years FILE ALLOWED: print "LINE:YEAR" for each four-digit year in FILE other
# than ALLOWED.
_years() {
    { grep -n -o -P -e "$YEAR_RE" "$1" || true; } | { grep -v -x -E "[0-9]+:${2}" || true; }
}

# _emails FILE: print "LINE:ADDRESS" for each email address in FILE other than
# CONTACT.
_emails() {
    { grep -n -o -E '[[:alnum:]._%+-]+@[[:alnum:].-]+\.[[:alpha:]]{2,}' "$1" || true; } \
        | awk -F: -v c="$CONTACT" 'tolower($2) != c'
}

# _link_targets FILE: print "LINE:TARGET" for every link or image target in the
# Markdown: inline [text](target), reference definitions "[id]: target", and
# href= or src= in raw HTML.
_link_targets() {
    {
        grep -n -o -E '\]\([^)[:space:]]+' "$1" | sed -E 's/^([0-9]+):\]\(/\1:/' || true
        grep -n -E '^[[:space:]]*\[[^]]+\]:[[:space:]]*[^[:space:]]+' "$1" \
            | sed -E 's/^([0-9]+):[[:space:]]*\[[^]]+\]:[[:space:]]*([^[:space:]]+).*$/\1:\2/' || true
        grep -n -o -E '(href|src)="[^"]*"' "$1" | sed -E 's/^([0-9]+):(href|src)="([^"]*)"$/\1:\3/' || true
    } | sort -t: -k1,1n
}

# _two_sentence_lines FILE: print "LINE: text" for each prose line that holds a
# sentence end followed by another sentence. Tables, code fences, raw HTML and
# headings are skipped; blockquote and list markers, code spans and link targets
# are stripped first. Conservative on purpose: a sentence end is a word of two or
# more letters (not a common abbreviation), optional closing quotes or brackets,
# then . ! or ?, then white space and a capital letter. "e.g. The" and "U.S. Treasury"
# pass because the word before the full stop is a single letter; a false alarm
# on an abbreviation would be worse than a missed sentence.
_two_sentence_lines() {
    python3 - "$1" <<'PY'
import re
import sys

ABBREV = {"al", "approx", "cf", "ch", "co", "corp", "dr", "eq", "etc", "fig",
          "inc", "incl", "jr", "ltd", "mr", "mrs", "ms", "no", "nos", "prof",
          "sec", "sr", "st", "vol", "vs"}
END = re.compile(r"(?<![\w.])([A-Za-z]{2,})[)\"'’”*_]*[.!?]+[)\"'’”*_]*"
                 r"\s+[\"'‘“(*_]*[A-Z]")

infence = False
for n, line in enumerate(open(sys.argv[1], encoding="utf-8"), 1):
    s = line.strip()
    if s.startswith(("```", "~~~")):
        infence = not infence
        continue
    if infence or not s or s.startswith(("|", "<", "#")):
        continue
    s = re.sub(r"^(>\s*)+", "", s)
    s = re.sub(r"^([-*+]|\d+[.)])\s+", "", s)
    s = re.sub(r"`[^`]*`", "code", s)
    s = re.sub(r"\]\([^)]*\)", "]", s)
    for m in END.finditer(s):
        if m.group(1).lower() not in ABBREV:
            print(f"{n}: {line.rstrip()}")
            break
PY
}

# Count PDF pages and check for the contact's mailto link, with stdlib python only.
# WeasyPrint writes compressed object streams, so /Type /Page and the link URI are
# not visible in the raw bytes: inflate every Flate stream and search those too.
# Prints "<pages> <has_mailto 0|1>".
_pdf_facts() {
    python3 - "$1" "mailto:${CONTACT}" <<'PY'
import re
import sys
import zlib

data = open(sys.argv[1], "rb").read()
chunks = [data]
for m in re.finditer(rb"(?<!end)stream\r?\n", data):
    end = data.find(b"endstream", m.end())
    if end < 0:
        break
    try:
        chunks.append(zlib.decompressobj().decompress(data[m.end():end]))
    except zlib.error:
        pass
blob = b"\n".join(chunks)
pages = len(re.findall(rb"/Type\s*/Page(?![A-Za-z])", blob))
mailto = 1 if sys.argv[2].encode() in blob else 0
print(pages, mailto)
PY
}

# Copy theme.css beside the HTML with its asset references adjusted. Raster
# images become data: URIs, because WeasyPrint names every image object in the
# PDF after the hash of the image's URL, so a file: URL would make the PDF's bytes
# depend on the checkout path. The page uses no raster image today; the rule is
# kept so adding one cannot break reproducibility. Every other url("../assets/...")
# gains one level, since the copy sits one directory deeper than theme.css. Fonts
# are embedded by content and need no inlining.
_stage_css() {   # _stage_css SRC DST
    python3 - "$1" "$2" <<'PY'
import base64
import re
import sys
from pathlib import Path

src, dst = Path(sys.argv[1]), Path(sys.argv[2])
assets = src.parent.parent / "assets"
raster = {".png": "image/png", ".jpg": "image/jpeg", ".jpeg": "image/jpeg",
          ".gif": "image/gif", ".webp": "image/webp"}


def swap(match):
    rel = match.group(2)
    mime = raster.get(Path(rel).suffix.lower())
    if mime is None:
        return f'url("../../assets/{rel}")'
    data = base64.b64encode((assets / rel).read_bytes()).decode("ascii")
    return f'url("data:{mime};base64,{data}")'


text = src.read_text(encoding="utf-8")
pattern = r'url\((["\']?)\.\./assets/([^"\')]+)\1\)'
dst.write_text(re.sub(pattern, swap, text), encoding="utf-8")
PY
}

# Succeed if no source changed (tracked or untracked) since commit $1.
_sources_clean_since() {
    local base="$1"
    git diff --quiet "$base" -- ${SOURCES[@]+"${SOURCES[@]}"} 2>/dev/null || return 1
    [[ -z "$(git ls-files --others --exclude-standard -- ${SOURCES[@]+"${SOURCES[@]}"} 2>/dev/null)" ]]
}

# ---- 1. tool checks ---------------------------------------------------------

_need pandoc 3.8
PANDOC_VER="$(_tool_version pandoc)"
WP_VER="not run"
if [[ $HTML_ONLY -eq 0 ]]; then
    _need weasyprint 61.0
    WP_VER="$(_tool_version weasyprint)"
    if ! command -v pdftotext >/dev/null 2>&1; then
        echo "error: pdftotext (poppler) not found on PATH; the checks on the PDF text need it" >&2
        _container_hint >&2
        exit 1
    fi
fi
if ! command -v python3 >/dev/null 2>&1; then
    echo "error: python3 not found on PATH (used to stage the stylesheet and for the lint and PDF checks)" >&2
    exit 1
fi

for f in "$MD" "$META" "$TEMPLATE" "$CSS"; do
    if [[ ! -f "$f" ]]; then
        echo "error: ${f} not found (repo root: ${REPO_ROOT})" >&2
        exit 1
    fi
done

# ---- 2. source lint ---------------------------------------------------------

lint_failed=0
_lint_error() {
    echo "error: lint: $*" >&2
    lint_failed=1
}

META_VERSION="$(_meta "$META" version)"
META_DATE="$(_meta "$META" date)"
META_CONTACT="$(_meta "$META" contact)"
TOC_DEPTH="$(_meta "$META" toc-depth)"
readonly META_VERSION META_DATE META_CONTACT TOC_DEPTH
# The year the page may print: the one in its date line, and no other.
ALLOWED_YEAR="${META_DATE##* }"
readonly ALLOWED_YEAR

# Header values. The date names the month only, so the page commits to no day.
if [[ ! "$META_VERSION" =~ ^[0-9]+\.[0-9]+(\.[0-9]+)?$ ]]; then
    _lint_error "${META} sets version '${META_VERSION}'; it must look like 1.0 or 1.0.1"
fi
if [[ ! "$META_DATE" =~ ^(January|February|March|April|May|June|July|August|September|October|November|December)\ [0-9]{4}$ ]]; then
    _lint_error "${META} sets date '${META_DATE}'; it must be a month and a year, such as 'December 2026'"
fi
if [[ "$TOC_DEPTH" != "0" ]]; then
    _lint_error "${META} sets toc-depth '${TOC_DEPTH}'; the one-pager has no contents, so it must be 0"
fi
if grep -q '^title:' "$META"; then
    _lint_error "${META} sets 'title:'; the title must come from the Markdown's '# ' heading"
fi

# Only the title may be a '# ' heading. Shell comments inside fenced code blocks
# look the same, so count outside fences only.
h1_count="$(awk '/^[[:space:]]*(```|~~~)/ { f = !f; next } !f && /^# / { n++ } END { print n + 0 }' "$MD")"
if [[ "$h1_count" != "1" ]]; then
    _lint_error "${MD} has ${h1_count} '# ' headings outside code blocks; it needs exactly one (the title)"
fi

# Check 2: the contact.
if [[ -z "$META_CONTACT" ]]; then
    _lint_error "${META} has no 'contact:' line; the page uses ${CONTACT}"
elif [[ "$META_CONTACT" != "$CONTACT" ]]; then
    _lint_error "${META} sets contact '${META_CONTACT}'; the page uses ${CONTACT}"
fi
if ! grep -q -F -e "$CONTACT" "$MD"; then
    _lint_error "${MD} never mentions ${CONTACT}"
fi

# Check 4: links and addresses. The PDF has no repository around it, so every
# link is an absolute URL, a mailto: or an in-page #heading.
if hits="$(_link_targets "$MD" | grep -v -E '^[0-9]+:(https?://|mailto:|#)')"; then
    _lint_error "${MD} has repo-relative links (use an absolute URL, a mailto: or a #heading):"
    printf '%s\n' "$hits" | sed 's/^/    line /' >&2
fi
for f in "$MD" "$META"; do
    if hits="$(_emails "$f")" && [[ -n "$hits" ]]; then
        _lint_error "${f} has an email address other than ${CONTACT}:"
        printf '%s\n' "$hits" | sed 's/^/    line /' >&2
    fi
done

# Check 5: banned terms.
BANNED_RE="$(_banned_regex)"
readonly BANNED_RE
if hits="$(grep -n -i -w -E -e "$BANNED_RE" "$MD")"; then
    _lint_error "${MD} uses a banned term (${BANNED[*]}); the page states no claim it cannot support:"
    printf '%s\n' "$hits" | sed 's/^/    line /' >&2
fi
for key in subtitle badge description; do
    if grep -q -i -w -E -e "$BANNED_RE" <<<"$(_meta "$META" "$key")"; then
        _lint_error "${META}: ${key} uses a banned term (${BANNED[*]})"
    fi
done

# Check 6: years.
if hits="$(_years "$MD" "$ALLOWED_YEAR")" && [[ -n "$hits" ]]; then
    _lint_error "${MD} names a year other than ${ALLOWED_YEAR}; the page commits to no dates:"
    printf '%s\n' "$hits" | sed 's/^/    line /' >&2
fi

# Check 7: one sentence per line.
if hits="$(_two_sentence_lines "$MD")" && [[ -n "$hits" ]]; then
    _lint_error "${MD} has more than one sentence on a line; start each sentence on a new line:"
    printf '%s\n' "$hits" | sed 's/^/    line /' >&2
fi

if [[ $lint_failed -ne 0 ]]; then
    echo "error: lint failed for ${MD}; nothing built" >&2
    exit 1
fi

# ---- 3. pandoc --------------------------------------------------------------

mkdir -p "$BUILD_DIR"
rm -f "$HTML" "${BUILD_DIR}/theme.css"
if ! _stage_css "$CSS" "${BUILD_DIR}/theme.css"; then
    echo "error: could not stage ${CSS} into ${BUILD_DIR}/ (missing asset?)" >&2
    exit 1
fi
# gfm brings raw HTML (the layout hooks) and GitHub alerts: "> [!NOTE]" becomes
# <div class="note"> with a <div class="title">, which theme.css styles as a
# callout. "+alerts" is gfm's default in pandoc 3.14 and is named to keep it so.
# The Markdown's "## " sections become h1, as theme.css expects.
if ! pandoc "$MD" \
        --from=gfm+alerts --to=html5 --standalone \
        --template="$TEMPLATE" \
        --metadata-file="$META" \
        --shift-heading-level-by=-1 \
        --syntax-highlighting=none \
        --css=theme.css -V asset-dir=../../assets \
        --fail-if-warnings \
        --output="$HTML"; then
    echo "error: pandoc failed on ${MD}" >&2
    exit 1
fi

# Check 4, continued: every in-page link must land on an element id, or the PDF
# gets a dead link.
dangling="$(comm -23 \
    <(grep -o 'href="#[^"]*"' "$HTML" | sed -e 's/^href="#//' -e 's/"$//' | sort -u) \
    <(grep -oE '(^|[[:space:]])id="[^"]*"' "$HTML" | sed -e 's/^.*id="//' -e 's/"$//' | sort -u))"
if [[ -n "$dangling" ]]; then
    echo "error: in-page links with no matching heading id in ${HTML}:" >&2
    printf '%s\n' "$dangling" | sed 's/^/    #/' >&2
    echo "  (heading ids are GitHub-style slugs: lower case, spaces to '-', punctuation dropped)" >&2
    exit 1
fi

# ---- 4. --html-only stops here ----------------------------------------------

if [[ $HTML_ONLY -eq 1 ]]; then
    echo "Done: pandoc ${PANDOC_VER}, WeasyPrint ${WP_VER}; HTML preview: ${HTML}"
    exit 0
fi

# ---- 5. WeasyPrint ----------------------------------------------------------

rm -f "$PDF_NEW" "$WP_LOG" "$TXT"
wp_rc=0
weasyprint "$HTML" "$PDF_NEW" 2>"$WP_LOG" || wp_rc=$?
if [[ -s "$WP_LOG" ]]; then
    sed 's/^/weasyprint: /' "$WP_LOG" >&2
fi
if [[ $wp_rc -ne 0 || ! -s "$PDF_NEW" ]]; then
    echo "error: weasyprint failed (exit ${wp_rc}); log: ${WP_LOG}" >&2
    exit 1
fi
# A missing anchor or font is a broken PDF. "Ignored" CSS warnings stay non-fatal.
if grep -q -E 'No anchor|Failed to load|cannot be loaded|ERROR' "$WP_LOG"; then
    echo "error: weasyprint reported a missing anchor or resource (see above); log: ${WP_LOG}" >&2
    exit 1
fi

# ---- 6. PDF checks ----------------------------------------------------------

pdf_failed=0
_pdf_error() {
    echo "error: $*" >&2
    pdf_failed=1
}

# Check 1: exactly one page. A longer text spills onto a second page; cut words,
# never shrink type below the floors in theme.css.
facts="$(_pdf_facts "$PDF_NEW")"
pages="${facts%% *}"
has_mailto="${facts##* }"
if [[ "$pages" != "1" ]]; then
    _pdf_error "${PDF_NEW} has ${pages:-0} pages; expected exactly 1 (cut words to fit)"
fi

# Check 2, continued: the contact is linked and printed.
if [[ "$has_mailto" != "1" ]]; then
    _pdf_error "${PDF_NEW} has no mailto:${CONTACT} link"
fi
pdftotext -enc UTF-8 -layout "$PDF_NEW" "$TXT"
if ! grep -q -F -e "$CONTACT" "$TXT"; then
    _pdf_error "the PDF text never shows ${CONTACT}"
fi

# Check 3: page 1 prints the version line, so a PDF not rebuilt after a metadata
# bump is caught. Runs of spaces are folded first: -layout pads to the page grid.
# The text is read whole before grep -q, which stops at the first match and would
# otherwise fail the pipe under pipefail.
version_line="Version ${META_VERSION} · ${META_DATE}"
page1="$(pdftotext -enc UTF-8 -f 1 -l 1 -layout "$PDF_NEW" - | tr -s ' ')"
if ! grep -q -F -e "$version_line" <<<"$page1"; then
    _pdf_error "page 1 of the PDF does not print '${version_line}'"
fi

# Check 4, continued: no address other than the contact reaches the page.
if hits="$(_emails "$TXT")" && [[ -n "$hits" ]]; then
    _pdf_error "the PDF text has an email address other than ${CONTACT}:"
    printf '%s\n' "$hits" | sed 's/^/    line /' >&2
fi

# Check 5, continued: banned terms in what the page prints, the header and footer
# included.
if hits="$(grep -n -i -w -o -E -e "$BANNED_RE" "$TXT")"; then
    _pdf_error "the PDF text uses a banned term:"
    printf '%s\n' "$hits" | sed 's/^/    line /' >&2
fi

# Check 6, continued: years in what the page prints.
if hits="$(_years "$TXT" "$ALLOWED_YEAR")" && [[ -n "$hits" ]]; then
    _pdf_error "the PDF text names a year other than ${ALLOWED_YEAR}:"
    printf '%s\n' "$hits" | sed 's/^/    line /' >&2
fi

if [[ $pdf_failed -ne 0 ]]; then
    echo "error: checks on ${PDF_NEW} failed; ${PDF} left alone" >&2
    exit 1
fi

# ---- 7. anti-churn: replace the committed PDF only for a real change --------

if [[ -f "$PDF" ]] && cmp -s "$PDF_NEW" "$PDF"; then
    echo "PDF unchanged: ${PDF} (${pages} page)"
else
    base=""
    if [[ -f "$PDF" ]]; then
        base="$(git log -1 --format=%H -- "$PDF" 2>/dev/null || true)"
    fi
    if [[ -n "$base" && $FORCE -eq 0 ]] && _sources_clean_since "$base"; then
        echo "warn: toolchain drift, keeping the committed PDF, pass --force" >&2
        echo "  (${PDF_NEW} differs from ${PDF}, but no source changed since ${base:0:12})" >&2
    else
        cp "$PDF_NEW" "$PDF"
        echo "Wrote ${PDF} (${pages} page)"
        if [[ -n "$base" ]] \
                && ! git diff --quiet "$base" -- "$MD" 2>/dev/null \
                && git diff --quiet "$base" -- "$META" 2>/dev/null; then
            echo "warn: ${MD} changed since ${base:0:12} but ${META} did not; bump version and date" >&2
        fi
    fi
fi

# ---- 8. summary -------------------------------------------------------------

echo "Done: pandoc ${PANDOC_VER}, WeasyPrint ${WP_VER}; HTML preview: ${HTML}"
