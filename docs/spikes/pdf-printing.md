# Spike: printing the report to PDF

TASK-043, WI-020, FR-013. Run on 2026-12-03, Windows 11, Tauri 2.13, WebView2 through `wry` 0.58 and `webview2-com` 0.39.

## Question

Can the report page (HTML and CSS, adr-005) be printed to a PDF file from Rust, on Windows, with the quality the report needs: A4 pages, selectable text with accents, embedded fonts, vector charts, colored backgrounds, and tables that do not split a row across pages.

## What was tried

A throwaway harness, not committed, opened a hidden Tauri window on a test page and printed it. The page had a Spanish heading with accents, a card with a background color, an SVG radar, a forced page break, and a 60-row table with `break-inside: avoid`. The output was inspected by reading the PDF bytes and by extracting its text page by page with the parser already in the project.

| Option | Result |
| :--- | :--- |
| WebView2 `ICoreWebView2_7::PrintToPdf` through the `webview2-com` crate | Works. 76 ms to print, 140 ms to load the page, 33 KB for 5 pages. |
| Headless `msedge.exe --print-to-pdf` | Works when given its own `--user-data-dir`; without it the call returned at once and wrote nothing. 96 KB for the same page. |
| `window.print()` | Not run. It opens the system print dialog, so the app cannot choose the file or the page setup. |
| A Rust PDF library | Not tried; adr-005 ruled it out because it cannot reuse the HTML, fonts and chart. |

## Findings for WebView2 `PrintToPdf`

- The page size comes from the print settings, not from CSS: `@page { size: A4 }` was ignored and the first output was Letter (612 by 792 points). Setting the width and height to 8.27 by 11.69 inches gave A4 (594.96 by 841.92 points). Margins are set the same way.
- Backgrounds are off by default and must be turned on with `SetShouldPrintBackgrounds(true)`; the header and footer are turned off with `SetShouldPrintHeaderAndFooter(false)`.
- Text stays text: the accents (`ñ`, `á`, `¿`, `—`) were extracted back unchanged, so the report stays searchable. The two Segoe UI fonts were embedded as subsets.
- The SVG radar produced no raster image in the PDF: it is vector.
- `break-before: page` worked, and `break-inside: avoid` kept every table row whole: four pages of 15 rows each, none split.
- A hidden window prints the same as a visible one, so the export does not need to show anything.
- The title of the HTML page becomes the PDF title.
- The call needs the WebView2 runtime that Tauri already requires. `PrintToPdf` and `CreatePrintSettings` exist in runtimes from 2020, far older than any runtime on a supported Windows 10 or 11.

## Not checked

- The PDF was not looked at on screen: colors, the chart's shape and the visual page breaks are inferred from the bytes and the extracted text. The first real report should be opened and read by the owner.
- The fonts the report design names (Inter, IBM Plex) were not tried; they must be bundled with the app or the page falls back to Segoe UI.
- A page with a long table inside a card, and a report of more than a few pages, were not tried.
- The report page was a local file. In the app it will be a route of the app itself, loaded in a hidden window, with the evaluation data passed to it; how that data is passed is a decision for TASK-044.

## Decision

WebView2 print-to-PDF is accepted. No new ADR is needed: adr-005 already says to print the HTML through the webview, and the spike found nothing that contradicts it.

## What TASK-044 needs, and an approval

Calling `PrintToPdf` needs three crates named in `src-tauri/Cargo.toml`: `webview2-com` 0.39, `windows` 0.62 and `windows-core` 0.62. All three are already in `Cargo.lock` at those versions because `wry` uses them, so nothing new is downloaded or compiled, but they would be new direct dependencies. The project rule is to ask before adding a dependency, so this needs approval before TASK-044 starts.

The core of the call, which worked in the spike, is below. It runs inside `WebviewWindow::with_webview`, in a Windows-only module, with `out` as the path of the PDF; the completion handler runs on the window's thread when the file has been written.

```rust
window.with_webview(move |webview| unsafe {
    let core = webview.controller().CoreWebView2().expect("webview");
    let environment = core.cast::<ICoreWebView2_2>().expect("v2").Environment().expect("environment");
    let settings = environment.cast::<ICoreWebView2Environment6>().expect("v6").CreatePrintSettings().expect("settings");
    settings.SetPageWidth(8.27).ok(); // A4, in inches
    settings.SetPageHeight(11.69).ok();
    settings.SetMarginTop(0.7).ok(); // and Bottom, Left, Right
    settings.SetShouldPrintBackgrounds(true).ok();
    settings.SetShouldPrintHeaderAndFooter(false).ok();
    let path = HSTRING::from(out.as_str());
    let handler = PrintToPdfCompletedHandler::create(Box::new(move |result, success| {
        // Runs when the file has been written: report success or the failure here.
        Ok(())
    }));
    core.cast::<ICoreWebView2_7>().expect("v7").PrintToPdf(PCWSTR(path.as_ptr()), &settings, &handler).expect("print");
})
```

Rules for the real implementation: print only after the page has finished loading and the chart has been drawn; write to a temporary file in the folder the user chose and rename it when the handler reports success, so a failed export leaves no partial file; report a failure to the user with a reason; close the hidden window afterwards.
