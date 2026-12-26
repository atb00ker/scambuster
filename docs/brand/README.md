# Scambuster Brand Kit

The brand for **Scambuster**, which helps people in India report fake bank links safely: note what they saw without opening the page again, black out anything private, and send a report they reviewed themselves to the bank, the hosting provider or the reporting authority.

The logo is **Specimen Jar**: a phishing hook kept under a glass jar. You study and record the bait without touching it. The jar is ink, the hook is Soft Sindoor red.

The main logo is the jar on its own, with no box behind it (`scambuster-mark`). The square `scambuster-icon` is kept for places where a website or app needs a square.

## What's Inside

- `logo/svg` and `logo/png`: every form of the logo.
  - `scambuster-mark`: the main logo, the jar alone on transparent. `-white` turns the jar light for dark backgrounds (the hook stays red).
  - `scambuster-icon`: the square version, the jar on a paper tile, for websites and apps that need a square. `-dark` is the ink tile, `-on-dark` lifts the tile to #2A343E for very dark backgrounds.
  - `scambuster-lockup`: jar plus wordmark. Use this wherever there is room. `-white` is for dark backgrounds.
  - `scambuster-wordmark`: "Scambuster" alone, in Atkinson Hyperlegible Bold converted to outlines (no font needed). `-white` is for dark backgrounds.
  - `scambuster-monochrome`: one colour on transparent, for themed icons, pinned tabs and print. `-white` is for dark backgrounds.
- `icons`: PNGs from 16 to 1024 px on the paper tile (`icon-*`) and the ink tile (`icon-dark-*`). Sizes 48 and below use a bolder small version with thicker lines and no glass shine. Also `favicon.ico` (16, 32, 48), `favicon.svg` (switches to light lines in dark mode), `favicon-dark.svg`, `apple-touch-icon-180.png`, `android-chrome-192.png` and `-512.png`, `maskable-192.png` and `-512.png`, `monochrome-432.png`, and a `site.webmanifest`.
- `social`: `github-avatar-500` and `banner-1280x640` (repo social preview, README header), plus a dark banner.
- `colors`: `palette.css` (CSS variables as light-dark() pairs), `tokens.json`, `palette.svg` and `palette.png`.

## Quick Use

Repo social preview: Settings, General, Social preview, upload `social/banner-1280x640.png`.

Website `<head>`:

```html
<link rel="icon" href="/favicon.ico" sizes="any">
<link rel="icon" href="/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="/apple-touch-icon-180.png">
<link rel="manifest" href="/site.webmanifest">
```

## Colours

Contrast is WCAG 2.x, against the canvas for text tokens and against accent-strong for on-accent.

| Token | Light | Dark | Use | Contrast |
| --- | --- | --- | --- | --- |
| canvas | #F7F3EE | #12171C | Page background | |
| surface | #FFFFFF | #1A2129 | Cards, panels, the report sheet | |
| line | #E4DDD5 | #2C343C | Dividers | |
| fg | #22303B | #F1ECE6 | Body text, titles | 12.2 / 15.3 |
| muted | #5B6670 | #A9B2BA | Secondary text | 5.3 / 8.4 |
| accent | #D9645A | #E27268 | Hook, warning marks, redaction bars (shapes only) | |
| accent-strong | #B0443A | #E27268 | Primary button fill | |
| on-accent | #FFFFFF | #12171C | Text on accent-strong | 5.6 / 5.9 |
| accent-text | #A33F36 | #F2948A | Warnings in text, Suspected labels, links | 5.7 / 8.0 |
| observed | #2E5B78 | #8DB9D6 | Observed labels, facts the reporter saw | 6.6 / 8.6 |
| ok | #3B7253 | #8CC7A6 | Marked As Sent, a next step done | 5.1 / 9.3 |
| paper | #FFF8F2 | #FFF8F2 | Light icon tile | |

Soft Sindoor (#D9645A) is for shapes only on light backgrounds; use accent-text for red text.

## Fonts

Atkinson Hyperlegible (headings, body, wordmark), made by the Braille Institute so letters that look alike stay distinct, which suits people checking a link letter by letter. JetBrains Mono for defanged links and evidence. Both are under the SIL Open Font License; ship them as local `woff2` files in the app.

## Rules

- Clear space around the icon is at least a quarter of its width; around a lockup, the height of the "S".
- Smallest sizes: icon 16 px (use the favicon files at 32 px and below), lockup 120 px wide.
- Only the hook is red. Keep the jar closed and the hook inside it; don't add a fish, a bank or a lock.
- Use the box-free mark or lockup by default, with the `-white` files on dark backgrounds. Where a square is needed, use the paper icon on light backgrounds and the dark or on-dark icon on dark ones.
- Use the files as they are: no stretching, rotating, outlines, shadows or gradients.
- In text, write "Scambuster" with a capital S.

## Branding Permissions

See [BRANDING.md](../../BRANDING.md) for logo and icon reuse, including in forks.
