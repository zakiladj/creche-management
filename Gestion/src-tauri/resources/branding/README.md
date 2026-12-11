# Crèche logo — action required

`creche-logo.png` is **missing** from this directory. It is expected at:

```
src-tauri/resources/branding/creche-logo.png
```

Generated official documents (the attestation d'inscription and the child
card PDFs) are already wired to use it — `pdf_service::logo::load_logo`
resolves it through Tauri's bundled-resource API and, until the real file is
placed here, cleanly skips drawing a logo (logging a clear warning
server-side) rather than embedding a broken image. Nothing crashes; the
documents just render without a logo in the meantime.

## To enable the logo

1. Place the real PNG at `src-tauri/resources/branding/creche-logo.png`.
2. Add the following to `bundle.resources` in `src-tauri/tauri.conf.json`
   (this repo intentionally does **not** declare it yet — Tauri's build
   script hard-fails if a declared resource file does not exist, which
   would break `cargo check`/`cargo build` for everyone until the file is
   supplied):

   ```json
   "resources": {
     "resources/branding/creche-logo.png": "branding/creche-logo.png"
   }
   ```

No code changes are needed beyond that — the logo will then be picked up
automatically in both dev and production builds, on macOS and Windows.
