//! Explorer-look command bar pictures taken from Windows' own pixels (`assets/cmdbar`, cut from a native
//! Windows 11 Explorer window at 200 %/250 %/300 %): the two-tone icons (grey shape + accent-blue part) are
//! not in Segoe Fluent Icons, so the real pictures are drawn instead of hand-built vectors.
//! Regenerate the PNGs with the snippet in tools/dev-loop/SCENARIOS.md ("命令栏图标素材").

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use gpui::RenderImage;
use rf_ui::IconName as L;

static CACHE: OnceLock<Mutex<HashMap<&'static str, Option<Arc<RenderImage>>>>> = OnceLock::new();

fn asset_name(icon: L) -> Option<&'static str> {
    Some(match icon {
        L::CirclePlus => "new",
        L::Scissors => "cut",
        L::Copy => "copy",
        L::ClipboardPaste => "paste",
        L::TextCursorInput => "rename",
        L::Share2 => "share",
        L::Trash => "delete",
        L::ArrowUpDown => "sort",
        L::LayoutGrid => "view",
        L::PanelRight => "details",
        L::ChevronDown => "caret",
        _ => return None,
    })
}

fn key_for(icon: L, dark: bool) -> Option<&'static str> {
    let name = asset_name(icon)?;
    let scale = crate::image_cache::ui_scale_percent();
    let v = if !dark {
        "l200"
    } else if scale >= 280 {
        "d300"
    } else if scale >= 235 {
        "d250"
    } else {
        "d200"
    };
    Some(match (v, name) {
        ("d200", "new") => "d200/new",
        ("d200", "cut") => "d200/cut",
        ("d200", "copy") => "d200/copy",
        ("d200", "paste") => "d200/paste",
        ("d200", "rename") => "d200/rename",
        ("d200", "share") => "d200/share",
        ("d200", "delete") => "d200/delete",
        ("d200", "sort") => "d200/sort",
        ("d200", "view") => "d200/view",
        ("d200", "details") => "d200/details",
        ("d200", "caret") => "d200/caret",
        ("l200", "new") => "l200/new",
        ("l200", "cut") => "l200/cut",
        ("l200", "copy") => "l200/copy",
        ("l200", "paste") => "l200/paste",
        ("l200", "rename") => "l200/rename",
        ("l200", "share") => "l200/share",
        ("l200", "delete") => "l200/delete",
        ("l200", "sort") => "l200/sort",
        ("l200", "view") => "l200/view",
        ("l200", "details") => "l200/details",
        ("l200", "caret") => "l200/caret",
        ("d250", "new") => "d250/new",
        ("d250", "cut") => "d250/cut",
        ("d250", "copy") => "d250/copy",
        ("d250", "paste") => "d250/paste",
        ("d250", "rename") => "d250/rename",
        ("d250", "share") => "d250/share",
        ("d250", "delete") => "d250/delete",
        ("d250", "sort") => "d250/sort",
        ("d250", "view") => "d250/view",
        ("d250", "details") => "d250/details",
        ("d250", "caret") => "d250/caret",
        ("d300", "new") => "d300/new",
        ("d300", "cut") => "d300/cut",
        ("d300", "copy") => "d300/copy",
        ("d300", "paste") => "d300/paste",
        ("d300", "rename") => "d300/rename",
        ("d300", "share") => "d300/share",
        ("d300", "delete") => "d300/delete",
        ("d300", "sort") => "d300/sort",
        ("d300", "view") => "d300/view",
        ("d300", "details") => "d300/details",
        ("d300", "caret") => "d300/caret",
        _ => return None,
    })
}

fn bytes(key: &str) -> Option<&'static [u8]> {
    match key {
        "d200/new" => Some(include_bytes!("../assets/cmdbar/d200/new.png")),
        "d200/cut" => Some(include_bytes!("../assets/cmdbar/d200/cut.png")),
        "d200/copy" => Some(include_bytes!("../assets/cmdbar/d200/copy.png")),
        "d200/paste" => Some(include_bytes!("../assets/cmdbar/d200/paste.png")),
        "d200/rename" => Some(include_bytes!("../assets/cmdbar/d200/rename.png")),
        "d200/share" => Some(include_bytes!("../assets/cmdbar/d200/share.png")),
        "d200/delete" => Some(include_bytes!("../assets/cmdbar/d200/delete.png")),
        "d200/sort" => Some(include_bytes!("../assets/cmdbar/d200/sort.png")),
        "d200/view" => Some(include_bytes!("../assets/cmdbar/d200/view.png")),
        "d200/details" => Some(include_bytes!("../assets/cmdbar/d200/details.png")),
        "d200/caret" => Some(include_bytes!("../assets/cmdbar/d200/caret.png")),
        "l200/new" => Some(include_bytes!("../assets/cmdbar/l200/new.png")),
        "l200/cut" => Some(include_bytes!("../assets/cmdbar/l200/cut.png")),
        "l200/copy" => Some(include_bytes!("../assets/cmdbar/l200/copy.png")),
        "l200/paste" => Some(include_bytes!("../assets/cmdbar/l200/paste.png")),
        "l200/rename" => Some(include_bytes!("../assets/cmdbar/l200/rename.png")),
        "l200/share" => Some(include_bytes!("../assets/cmdbar/l200/share.png")),
        "l200/delete" => Some(include_bytes!("../assets/cmdbar/l200/delete.png")),
        "l200/sort" => Some(include_bytes!("../assets/cmdbar/l200/sort.png")),
        "l200/view" => Some(include_bytes!("../assets/cmdbar/l200/view.png")),
        "l200/details" => Some(include_bytes!("../assets/cmdbar/l200/details.png")),
        "l200/caret" => Some(include_bytes!("../assets/cmdbar/l200/caret.png")),
        "d250/new" => Some(include_bytes!("../assets/cmdbar/d250/new.png")),
        "d250/cut" => Some(include_bytes!("../assets/cmdbar/d250/cut.png")),
        "d250/copy" => Some(include_bytes!("../assets/cmdbar/d250/copy.png")),
        "d250/paste" => Some(include_bytes!("../assets/cmdbar/d250/paste.png")),
        "d250/rename" => Some(include_bytes!("../assets/cmdbar/d250/rename.png")),
        "d250/share" => Some(include_bytes!("../assets/cmdbar/d250/share.png")),
        "d250/delete" => Some(include_bytes!("../assets/cmdbar/d250/delete.png")),
        "d250/sort" => Some(include_bytes!("../assets/cmdbar/d250/sort.png")),
        "d250/view" => Some(include_bytes!("../assets/cmdbar/d250/view.png")),
        "d250/details" => Some(include_bytes!("../assets/cmdbar/d250/details.png")),
        "d250/caret" => Some(include_bytes!("../assets/cmdbar/d250/caret.png")),
        "d300/new" => Some(include_bytes!("../assets/cmdbar/d300/new.png")),
        "d300/cut" => Some(include_bytes!("../assets/cmdbar/d300/cut.png")),
        "d300/copy" => Some(include_bytes!("../assets/cmdbar/d300/copy.png")),
        "d300/paste" => Some(include_bytes!("../assets/cmdbar/d300/paste.png")),
        "d300/rename" => Some(include_bytes!("../assets/cmdbar/d300/rename.png")),
        "d300/share" => Some(include_bytes!("../assets/cmdbar/d300/share.png")),
        "d300/delete" => Some(include_bytes!("../assets/cmdbar/d300/delete.png")),
        "d300/sort" => Some(include_bytes!("../assets/cmdbar/d300/sort.png")),
        "d300/view" => Some(include_bytes!("../assets/cmdbar/d300/view.png")),
        "d300/details" => Some(include_bytes!("../assets/cmdbar/d300/details.png")),
        "d300/caret" => Some(include_bytes!("../assets/cmdbar/d300/caret.png")),
        _ => None,
    }
}

/// The Explorer-look picture for `icon` (16 logical px), or `None` for icons without an asset.
pub fn picture(icon: L, dark: bool) -> Option<Arc<RenderImage>> {
    let key = key_for(icon, dark)?;
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = cache.lock().unwrap().get(key) {
        return hit.clone();
    }
    let img = bytes(key).and_then(|b| {
        let decoded = image::load_from_memory(b).ok()?;
        let mut buf = decoded.to_rgba8();
        crate::icon_theme::to_bgra(buf.as_mut());
        Some(Arc::new(RenderImage::new(vec![image::Frame::new(buf)])))
    });
    cache.lock().unwrap().insert(key, img.clone());
    img
}

/// Logical px nudge so each asset's 16x16 cell sits where Explorer draws it inside our button
/// (measured against the native bar at 200 %: our buttons lay the icon cell ~1.4 px right / 0.5 px low).
pub fn nudge(icon: L) -> (f32, f32) {
    match icon {
        L::PanelRight => (0.0, 0.0),
        L::CirclePlus => (-0.5, -0.5),
        L::Share2 => (-1.0, -0.5),
        L::Trash => (-1.6, -0.5),
        L::ChevronDown => (0.0, 0.0),
        _ => (-1.4, -0.5),
    }
}
