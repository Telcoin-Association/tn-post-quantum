# Vendored assets for the one-pager

The one-pager under `one-pager/` uses these files.
They are copied once and committed, so the PDF builds offline and gives the same bytes on every run.
Nothing here is downloaded at build time.

- **Fonts** by Vercel are under `fonts/geist/`: the page is set in Geist, with Geist Mono for any code.
  Only the faces that `one-pager/theme.css` declares are here: Regular, Italic, Medium, SemiBold and Bold, and Geist Mono Regular.
  Both licence files from the upstream tag are kept beside them (`OFL.txt` carries the current copyright line, `LICENSE.txt` the original one).
  The fonts are licensed under the SIL Open Font License 1.1.
- **Logos** are Telcoin Association brand assets, used with permission.
  They are plain SVG with no text, fonts or external references, so they render as vectors.
  `telcoin-network-light.svg` draws a white wordmark for the navy header band.
  `telcoin-association-dark.svg` draws a `#424761` wordmark for the light footer strip.

## Where they come from

Every file is a byte-for-byte copy from the `tn-node-deployment` repository, directory `docs/partner/assets/`, at commit `dd06c54b7ed0f3f7645f19741ce5cd0b4d4eb7be` (its `main` on 3 December 2026).
That repository's `docs/partner/assets/README.md` records the upstream source of each file.
In short:

- Geist and its licence files come from the `v1.7.2` tag of [vercel/geist-font](https://github.com/vercel/geist-font), commit `a73329da8fc62afc917f796555202e4997f79b7c`, as the static per-weight `.woff2` files.
- `telcoin-network-light.svg` was fetched from the Telcoin Network website.
- `telcoin-association-dark.svg` is a recolour of the Association's white wordmark made in `tn-node-deployment`: the wordmark paths changed from white to `#424761`, and nothing else.

| File | Bytes | SHA-256 | Last changed in `tn-node-deployment` | Licence |
|---|---|---|---|---|
| `fonts/geist/Geist-Regular.woff2` | 45228 | `12e7c80de776bc74044973a26bb96842ca4bfe9e16fc6128fa5c6420e8e1d8fc` | `13311459d898` | OFL 1.1 |
| `fonts/geist/Geist-Italic.woff2` | 46888 | `8578979dfae2571b59f5eb15240ce466a926117c3da4e5261503fd728bb0d4da` | `13311459d898` | OFL 1.1 |
| `fonts/geist/Geist-Medium.woff2` | 46464 | `ed653645d0ea78ec2aeda9d705158e9c6b323efe507e0ab25cc483ae9182e97d` | `13311459d898` | OFL 1.1 |
| `fonts/geist/Geist-SemiBold.woff2` | 46304 | `162dcce19c895344a8eeee8482017d975f8e555d90da21d4343e31e8c9334d79` | `13311459d898` | OFL 1.1 |
| `fonts/geist/Geist-Bold.woff2` | 46668 | `25c8b03dbf9668157bfb8448c0a8aa234d8c85222499295845035acbae184870` | `13311459d898` | OFL 1.1 |
| `fonts/geist/GeistMono-Regular.woff2` | 50764 | `67b27e8a75395c074cc23656acf208ccd69e674da4cad2c7d6dfa254272ad7e8` | `13311459d898` | OFL 1.1 |
| `fonts/geist/OFL.txt` | 4383 | `c683bfbcc7e087f5d37a54ef628f10387c451a83ddc459b151403a164ac46c90` | `13311459d898` | OFL 1.1 (licence text) |
| `fonts/geist/LICENSE.txt` | 4368 | `930853ee1daa68554d9e35c8a9175affb74f699fad9a5da6ee5ebe76379d9137` | `13311459d898` | OFL 1.1 (licence text) |
| `logos/telcoin-network-light.svg` | 16195 | `3094cdd0523665d8548737ac40e299c1ecd36670a9b002f7f30d87868fa2b528` | `7fb7c8d59714` | Telcoin Association brand asset, used with permission |
| `logos/telcoin-association-dark.svg` | 20257 | `d1e3239bb450b0037d0c507184205f00096494a6c6eb7ce884891ee0aa106f51` | `9a0f5d3ded95` | Telcoin Association brand asset, used with permission |

## Checking and refreshing

Check every file against this table with `sha256sum` from the repository root:

```
cd assets && sha256sum fonts/geist/* logos/*
```

To refresh a file, copy it again from `tn-node-deployment/docs/partner/assets/`, and update its size, hash and commit here in the same commit.
`file` should report "Web Open Font Format (Version 2)" for a font and "SVG Scalable Vector Graphics image" for a logo.
A change under `assets/` can move the PDF's bytes, so rebuild the page afterwards.
