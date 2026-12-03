# Telcoin Network and quantum computing

This repository holds two documents about how Telcoin Network mainnet v1.0.0 stands against quantum computers and other advances in code-breaking, and the evidence behind them.
One is a public one-page PDF that reports where the network stands today and what the plan is.
The other is an internal report that proposes improvements to that plan, and strategies for the day a large quantum computer, or an equivalent break in today's cryptography, arrives.

## What is here

| Path | What it holds | Audience |
|---|---|---|
| `one-pager/` | The one-page PDF `telcoin-network-quantum.pdf`, its Markdown source, `metadata.yaml`, `template.html` and `theme.css` | Public |
| `assets/` | The Geist fonts and two logos the PDF uses, with their provenance in `assets/README.md` | Public, through the PDF |
| `tools/` | `build-pdf.sh` and the `Dockerfile` for its toolchain | Maintainers |
| `report/` | `post-quantum-plan-review.md`, the review of the plan | Internal |
| `research/` | The evidence both documents cite, including the strategy as it was received | Internal |
| `research/evidence/` | The key-exchange probe and the signature benchmark: source, lockfile, scripts and recorded output | Internal |
| `follow-ups/` | Standalone notes on things the review noticed in the code that are outside its scope | Internal |
| `tasks/` | Working files; not committed (see `.gitignore`) | Nobody |

## Public versus internal

Only the one-pager is meant to be read outside the Telcoin Association.
It states what protects each part of the network today, which parts are exposed, and what the plan is, in plain words and without dates.

The one-pager makes forward-looking statements to token holders, so it is a draft until the Association's legal and communications review has passed it.

Everything under `report/`, `research/` and `follow-ups/` is internal.
Each file there starts with a line saying so, and it may be candid about weaknesses.
Do not quote it on the page, and do not send it outside.
Split it out before this repository ever gets a public remote.

This repository has no remote today, so the page links to no repository.
Its only contact is `devs@telcoin.org`.

## Build the one-pager

The build runs in a container, so nothing is installed on the host.
From the repository root:

```
docker build -t tn-pq-pdf-tools tools/
docker run --rm -u "$(id -u):$(id -g)" -e HOME=/tmp -v "$PWD:/w" -w /w tn-pq-pdf-tools bash tools/build-pdf.sh
```

Building the image needs the network, for apt and pip.
Running the build does not, and it also works with `--network none`.
It writes `one-pager/telcoin-network-quantum.pdf`, and scratch output (an HTML preview, the PDF text and the WeasyPrint log) to `one-pager/build/`, which is not committed.
The same sources and the same image give the same bytes: a second run prints `PDF unchanged`.

Options, given after `tools/build-pdf.sh`:

- `--html-only` lints the source and writes the HTML preview without running WeasyPrint.
- `--force` replaces the committed PDF even when no source changed since the commit that last wrote it.
  Without it, a PDF that differs only because the toolchain changed is kept, and the build warns about toolchain drift.

To look at the page as an image, render it inside the same container:

```
docker run --rm -u "$(id -u):$(id -g)" -e HOME=/tmp -v "$PWD:/w" -w /w tn-pq-pdf-tools pdftoppm -png -r 110 -singlefile one-pager/telcoin-network-quantum.pdf one-pager/build/page
```

### What the build refuses

The build fails, with a message naming the line, unless all of these hold:

1. The PDF is exactly one page.
2. `contact` in `metadata.yaml` is `devs@telcoin.org`, the Markdown mentions it, and the PDF prints it and links to it.
3. Page 1 prints `Version <version> · <date>` with the values in `metadata.yaml`.
   The version looks like `1.0` or `1.0.1`, and the date is a month and a year, such as `December 2026`.
4. Every link is an absolute URL, a `mailto:` or a link to a heading on the page, and every heading link lands on a heading.
   No email address other than the contact appears.
5. None of these words appears, in any case and as a whole word: resistant, resistance, safe, proof, agnostic, reth, qubit, qubits.
   The page is an inventory and a plan, and these words read as claims the network cannot yet support.
   The check covers the Markdown, the subtitle, badge and description in `metadata.yaml`, and the PDF text.
6. No four-digit year appears in the Markdown or the PDF text other than the year of `date`, because the page commits to no dates.
   A number joined to a name by a hyphen, such as RSA-2048, is not read as a year.
7. Each prose line of the Markdown holds one sentence.

The list of banned words lives in one array near the top of `tools/build-pdf.sh`, with the reason beside it.

## Writing the page

- The title is the single `#` heading of `one-pager/telcoin-network-quantum.md`.
  `metadata.yaml` holds the subtitle, the badge, the version, the date and the contact; bump `version` and `date` with every change to the text.
- The page has three layout hooks, described at the top of `one-pager/theme.css`: `<div class="wide">` for the note and the "What protects what" table, `<div class="columns">` for the two columns below it, and `<div class="col-break"></div>` where the right column starts.
- A note written as `> [!NOTE]` prints as a pale blue callout.
- Write one sentence per line, in British English.
- The page is full at about 620 words, counting the table.
  The left column is the tight one: when it runs past the foot of the page, the whole right column moves to a second page and the build fails.
  Each extra line in the table costs a line in both columns.
- In the table, a 12-word cell fits on two lines in the Path column and wraps to three in the Protected by and Exposure columns; a row is as tall as its tallest cell.
  Keep cells short, and keep the first column's labels to two words, because that column never wraps.
- Fit by cutting words, never by shrinking type below the floors in `theme.css` (7.5pt for body text, 7pt for table text).
- After every change, rebuild and look at the rendered page.

## Toolchain

`tools/Dockerfile` follows the recipe the `tn-node-deployment` repository documents for its partner PDFs.
The PDF's line breaks depend on Pango and HarfBuzz, so both base images are pinned by digest and the Python packages by version.

The image built on 3 December 2026 (`tn-pq-pdf-tools`, id `sha256:c7f32b814c09ea1f40dc5e974a8cbab3288cbcb67388d403e807c17bdb9b81b0`) reports:

| Component | Version |
|---|---|
| Base image | `ubuntu:26.04@sha256:d66b366dac61b575bee2aef07e9c26e8070096fbe84a3d4d3eb0da069b5d76db` |
| pandoc | 3.14, the static binary from `pandoc/minimal:3.14@sha256:652137d4297489195e767ab364849c905932de5e4e1a65442b94cede6bf7603e` |
| WeasyPrint | 70.0, in a venv on Python 3.14.4 (pydyf 0.13.0, fonttools 4.69.1, tinycss2 1.5.1, cssselect2 0.10.1) |
| Pango | 1.57.0 (Ubuntu package `1.57.0-1`) |
| HarfBuzz | 12.3.2 (Ubuntu package `12.3.2-2`) |
| poppler | 26.01.0 (Ubuntu package `26.01.0-2ubuntu0.3`) |
| git | 2.53.0, used only to tell a real change from toolchain drift |

After moving a pin, rebuild the image, rebuild the page with `--force`, check the rendered page, and update this table.
