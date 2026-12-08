# Arnora Writer release checklist

The steps for a release that can't be done from CI or a cloud session. Work through them
in order for 0.1.0, and again (shortened) for later releases.

## 1. Get a build to try

The **Release Build** workflow builds unsigned installers for macOS (Universal), Windows
and Linux. It runs on any pull request that changes the version, icons or release
workflows, and you can start it by hand from **Actions → Release Build → Run workflow**.

1. Open the workflow run and download `bundles-universal-apple-darwin` from **Artifacts**
   (kept for 7 days).
2. Unzip it and open the `.dmg` under `dmg/`. Drag **Arnora Writer** to Applications.
3. The build isn't code-signed, so the first launch needs **right-click → Open → Open**.
   If macOS still refuses, run `xattr -dr com.apple.quarantine "/Applications/Arnora Writer.app"`.

Or build it yourself: `npm ci && npm run tauri build`. The installer is in
`src-tauri/target/release/bundle/`.

## 2. First launch

- [ ] The window, Dock icon and About dialog show **Arnora Writer** and the book icon,
      not Kindling's flame.
- [ ] About shows version **0.1.0** and credits Kindling.
- [ ] No network prompt or update banner appears (there is no updater).
- [ ] The library is new and empty: Arnora Writer never reads a Kindling library.

## 3. One real book per preset

Pick one finished manuscript and make it three editions, one per preset.

| Preset     | Edition                  | Proof with                                       |
| ---------- | ------------------------ | ------------------------------------------------ |
| Stargazer  | IngramSpark 6 x 9, bleed | IngramSpark eProof                               |
| Moonfish   | KDP paperback 6 x 9      | KDP Print Previewer                              |
| Bitterling | KDP paperback with bleed | KDP Print Previewer                              |
| Any        | Retail EPUB              | EPUBCheck, then Kindle Previewer and Apple Books |

For each edition:

- [ ] Import the manuscript (`.docx` from Word or Google Docs, Markdown or Scrivener) and
      check the mapping preview splits chapters and scenes where you expect.
- [ ] Preflight shows no errors. Read every warning.
- [ ] Export the PDF and the cover spec sheet.
- [ ] Upload the PDF as a **draft** title. Neither KDP's Print Previewer nor IngramSpark's
      eProof publishes anything until you approve it.
- [ ] Note anything they flag (margins, fonts, page count, bleed) and send it back here.

KDP hardcover needs at least 75 pages; preflight blocks shorter books on purpose.

## 4. EPUBCheck

1. `brew install epubcheck` (or download it from w3c/epubcheck and keep the folder in
   `~/Downloads`). Arnora Writer finds it on its own; it never downloads it.
2. Export the EPUB edition. The export result shows EPUBCheck's verdict.
3. Optional, from the repository: `cd src-tauri && cargo test --lib
epub::tests::the_sample_passes_epubcheck -- --ignored`.

- [ ] EPUBCheck reports no errors for your real book.
- [ ] The EPUB opens in Kindle Previewer and Apple Books with the cover, contents and
      ornaments right.

## 5. Tidy the repository

- [ ] Delete leftover branches on GitHub (**Branches → All branches**), for example
      `claude/phase6-preflight` and the merged `claude/project-thread-*` branches. The
      cloud session can't delete remote branches.
- [ ] Optional: replace the placeholder art. Swap the SVGs in `static/arnora/` (same file
      names and proportions) and regenerate the app icons from a 1024 px PNG with
      `npx tauri icon your-icon.png -o src-tauri/icons`.

## 6. Tag and publish (only after 1 to 5 pass)

1. Set the date on the `## [0.1.0]` heading in `CHANGELOG.md` and commit it to `main`.
2. Tag: `git tag v0.1.0 && git push origin v0.1.0`.
3. The **Release** workflow builds every platform and creates a **draft** GitHub release
   with installers and `checksums.sha256`.
4. Read the draft, then press **Publish release**. Nothing is public until you do.

## Known limits in 0.1.0

- Builds aren't code-signed. To sign macOS builds later, add the Apple secrets named in
  `.github/workflows/release.yml`.
- Re-importing an edited `.docx` into an existing project isn't supported yet; import it
  as a new project.
- KDP hardcover and IngramSpark spine widths on the cover spec are estimates. Use the
  platform's own cover template for final art.
- Windows and Linux builds are built by CI but haven't been tried by hand.
