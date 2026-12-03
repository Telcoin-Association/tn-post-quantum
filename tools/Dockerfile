# =============================================================================
# tools/Dockerfile -- the toolchain that builds the one-pager PDF
#
# pandoc turns one-pager/telcoin-network-quantum.md into HTML, WeasyPrint lays
# that HTML out as an A4 page, and poppler's pdftotext and pdftoppm read the
# result back for the checks and for a PNG preview. Nothing is installed on
# the host.
#
# The recipe is the one tn-node-deployment documents for its partner PDFs
# (AGENTS.md, "Partner documents"): Ubuntu 26.04 for Pango and HarfBuzz, whose
# versions decide where lines break and so what bytes the PDF has; WeasyPrint
# 70.0 from pip in a venv; and the static pandoc binary of the official
# pandoc/minimal image, because apt's pandoc is too old. Both base images are
# pinned by digest, so a rebuild gets the same layers until someone moves the
# pins on purpose (see README.md for the versions this image reports).
#
# Build and run from the repository root:
#   docker build -t tn-pq-pdf-tools tools/
#   docker run --rm -u "$(id -u):$(id -g)" -e HOME=/tmp -v "$PWD:/w" -w /w \
#       tn-pq-pdf-tools bash tools/build-pdf.sh
# Building the image needs the network (apt and pip). Running it does not.
# =============================================================================

# pandoc/minimal is a static binary on an image with no shell; only the binary
# is taken from it.
FROM pandoc/minimal:3.14@sha256:652137d4297489195e767ab364849c905932de5e4e1a65442b94cede6bf7603e AS pandoc

FROM ubuntu:26.04@sha256:d66b366dac61b575bee2aef07e9c26e8070096fbe84a3d4d3eb0da069b5d76db

# No recommended packages: the page embeds its own fonts (assets/fonts/geist),
# and a stray system font would only matter as a silent fallback. git is not
# part of the text stack: tools/build-pdf.sh reads the history with it to tell a
# real change from toolchain drift (see --force there).
RUN apt-get update \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        python3-venv \
        poppler-utils \
        libpango-1.0-0 \
        libpangoft2-1.0-0 \
        libharfbuzz0b \
        libharfbuzz-subset0 \
        git \
    && rm -rf /var/lib/apt/lists/*

# WeasyPrint in a venv owned by root and readable by everyone, so the build
# runs as the caller's unprivileged uid. Its dependencies are pinned too, at the
# versions pip chose for weasyprint==70.0 on 3 December 2026: pydyf writes the
# PDF and fonttools subsets the fonts, so either could move the PDF's bytes.
RUN python3 -m venv /opt/weasyprint \
    && /opt/weasyprint/bin/pip install --no-cache-dir \
        weasyprint==70.0 \
        brotli==1.2.1 \
        cffi==2.1.1 \
        cssselect2==0.10.1 \
        fonttools==4.69.1 \
        pillow==13.0.0 \
        pycparser==3.12 \
        pydyf==0.13.0 \
        pyphen==0.19.0 \
        tinycss2==1.5.1 \
        tinyhtml5==2.1.0 \
        webencodings==0.6.1 \
        zopfli==0.4.3
ENV PATH="/opt/weasyprint/bin:${PATH}"

COPY --from=pandoc /usr/local/bin/pandoc /usr/local/bin/pandoc

WORKDIR /w
