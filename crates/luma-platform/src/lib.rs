//! The only crate that talks to macOS.

use objc2::AllocAnyThread;
use objc2::MainThreadMarker;
use objc2::rc::autoreleasepool;
use objc2_app_kit::{
    NSApplicationActivationPolicy, NSBitmapImageRep, NSDeviceRGBColorSpace, NSGraphicsContext,
    NSImage, NSScreen, NSWorkspace,
};
use objc2_foundation::{NSFileManager, NSPoint, NSRect, NSSize, NSString, NSURL};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Opens a file, folder or app the way a double click in Finder would.
pub fn open(path: &Path) -> io::Result<()> {
    let output = Command::new("/usr/bin/open").arg(path).output()?;
    if output.status.success() {
        Ok(())
    } else {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        Err(io::Error::other(message))
    }
}

/// Moves an item to the Trash. Nothing is deleted permanently.
pub fn trash(path: &Path) -> io::Result<()> {
    let path = path
        .to_str()
        .ok_or_else(|| io::Error::other("path is not valid UTF-8"))?;
    autoreleasepool(|_| {
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        NSFileManager::defaultManager()
            .trashItemAtURL_resultingItemURL_error(&url, None)
            .map_err(|e| io::Error::other(e.localizedDescription().to_string()))
    })
}

/// The Finder icon for `path` as `size`×`size` premultiplied RGBA.
/// Call from the main thread.
pub fn icon_rgba(path: &Path, size: usize) -> Option<Vec<u8>> {
    let path = NSString::from_str(path.to_str()?);
    autoreleasepool(|_| {
        let image = NSWorkspace::sharedWorkspace().iconForFile(&path);
        let side = size as f64;
        let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(side, side));
        draw_rgba(&image, size, size, rect)
    })
}

/// An image file scaled and cropped to fill `width`×`height`, as RGBA.
/// Reads any format AppKit understands, including HEIC.
pub fn image_rgba(path: &Path, width: usize, height: usize) -> Option<Vec<u8>> {
    let path = NSString::from_str(path.to_str()?);
    autoreleasepool(|_| {
        let image = NSImage::initWithContentsOfFile(NSImage::alloc(), &path)?;
        let size = image.size();
        if size.width <= 0.0 || size.height <= 0.0 {
            return None;
        }
        let (w, h) = (width as f64, height as f64);
        let scale = (w / size.width).max(h / size.height);
        let (dw, dh) = (size.width * scale, size.height * scale);
        let origin = NSPoint::new((w - dw) / 2.0, (h - dh) / 2.0);
        draw_rgba(
            &image,
            width,
            height,
            NSRect::new(origin, NSSize::new(dw, dh)),
        )
    })
}

fn draw_rgba(image: &NSImage, width: usize, height: usize, rect: NSRect) -> Option<Vec<u8>> {
    // SAFETY: a null `planes` pointer asks AppKit to allocate the pixels, and
    // the other arguments describe 8-bit interleaved RGBA.
    let bitmap = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            width as isize,
            height as isize,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            (width * 4) as isize,
            32,
        )
    }?;
    let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&bitmap)?;
    NSGraphicsContext::saveGraphicsState_class();
    NSGraphicsContext::setCurrentContext(Some(&context));
    image.drawInRect(rect);
    context.flushGraphics();
    NSGraphicsContext::restoreGraphicsState_class();

    let data = bitmap.bitmapData();
    if data.is_null() {
        return None;
    }
    // SAFETY: the bitmap owns `height` rows of `width * 4` bytes, as requested
    // above, and outlives this copy.
    Some(unsafe { std::slice::from_raw_parts(data, width * height * 4) }.to_vec())
}

/// The image macOS shows behind the desktop. Call from the main thread.
pub fn system_wallpaper() -> Option<PathBuf> {
    let main_thread = MainThreadMarker::new()?;
    autoreleasepool(|_| {
        let screen = NSScreen::mainScreen(main_thread)?;
        let url = NSWorkspace::sharedWorkspace().desktopImageURLForScreen(&screen)?;
        Some(PathBuf::from(url.path()?.to_string()))
    })
}

/// Bundle paths of the other apps that currently show in the Dock.
pub fn running_apps() -> Vec<PathBuf> {
    let own = std::process::id() as i32;
    autoreleasepool(|_| {
        NSWorkspace::sharedWorkspace()
            .runningApplications()
            .iter()
            .filter(|app| {
                app.activationPolicy() == NSApplicationActivationPolicy::Regular
                    && app.processIdentifier() != own
            })
            .filter_map(|app| Some(PathBuf::from(app.bundleURL()?.path()?.to_string())))
            // luma's own Files windows stand in for Finder.
            .filter(|path| !path.ends_with("Finder.app"))
            .collect()
    })
}

/// Puts the Mac to sleep.
pub fn sleep() -> io::Result<()> {
    Command::new("/usr/bin/pmset")
        .arg("sleepnow")
        .output()
        .map(drop)
}
