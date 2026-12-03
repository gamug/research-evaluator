//! Prints a webview's page to a PDF file through WebView2 (adr-005; spike in
//! `docs/spikes/pdf-printing.md`). The page size and margins come from the print settings, not
//! from CSS, because WebView2 ignores `@page { size }`.

use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use tauri::WebviewWindow;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2Environment6, ICoreWebView2_2, ICoreWebView2_7,
};
use webview2_com::PrintToPdfCompletedHandler;
use windows_core::{Interface, HSTRING, PCWSTR};

/// A4 in inches.
const PAGE_WIDTH: f64 = 8.27;
const PAGE_HEIGHT: f64 = 11.69;
const MARGIN: f64 = 0.7;
const PRINT_TIMEOUT: Duration = Duration::from_secs(60);

/// Prints the page of `window` to `out` and waits until the file is written. Blocks the calling
/// thread, so it must not run on the thread that serves the window.
pub fn print_to_pdf(window: &WebviewWindow, out: &Path) -> Result<(), String> {
    let (done, wait) = mpsc::channel::<Result<(), String>>();
    let target = HSTRING::from(out.as_os_str());
    window
        .with_webview(move |webview| {
            let started = unsafe { start_print(&webview, &target, done.clone()) };
            if let Err(reason) = started {
                let _ = done.send(Err(reason));
            }
        })
        .map_err(|error| format!("The report page could not be printed: {error}"))?;
    wait.recv_timeout(PRINT_TIMEOUT)
        .map_err(|_| "Printing the report took too long.".to_owned())?
}

unsafe fn start_print(
    webview: &tauri::webview::PlatformWebview,
    target: &HSTRING,
    done: mpsc::Sender<Result<(), String>>,
) -> Result<(), String> {
    let failed = |what: &str, error: windows_core::Error| format!("{what}: {error}");
    let core = webview
        .controller()
        .CoreWebView2()
        .map_err(|e| failed("The webview is not available", e))?;
    let environment = core
        .cast::<ICoreWebView2_2>()
        .and_then(|core| core.Environment())
        .map_err(|e| failed("The webview cannot print", e))?;
    let settings = environment
        .cast::<ICoreWebView2Environment6>()
        .and_then(|environment| environment.CreatePrintSettings())
        .map_err(|e| failed("The webview cannot print", e))?;
    let _ = settings.SetPageWidth(PAGE_WIDTH);
    let _ = settings.SetPageHeight(PAGE_HEIGHT);
    let _ = settings.SetMarginTop(MARGIN);
    let _ = settings.SetMarginBottom(MARGIN);
    let _ = settings.SetMarginLeft(MARGIN);
    let _ = settings.SetMarginRight(MARGIN);
    let _ = settings.SetShouldPrintBackgrounds(true);
    let _ = settings.SetShouldPrintHeaderAndFooter(false);

    let handler = PrintToPdfCompletedHandler::create(Box::new(move |result, success| {
        let outcome = match result {
            Ok(()) if success => Ok(()),
            Ok(()) => Err("The report could not be written.".to_owned()),
            Err(error) => Err(format!("The report could not be written: {error}")),
        };
        let _ = done.send(outcome);
        Ok(())
    }));
    core.cast::<ICoreWebView2_7>()
        .and_then(|core| core.PrintToPdf(PCWSTR(target.as_ptr()), &settings, &handler))
        .map_err(|e| failed("The report could not be printed", e))
}
