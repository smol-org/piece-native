use std::borrow::Cow;

use anyhow::Result;
use gpui::{AssetSource, SharedString};

#[derive(rust_embed::RustEmbed)]
#[folder = "../../assets/fonts"]
#[prefix = "fonts/"]
pub(crate) struct Fonts;

// gen/ holds drafts and is never embedded.
#[derive(rust_embed::RustEmbed)]
#[folder = "../../assets/icons"]
#[prefix = "icons/"]
#[include = "free/*.svg"]
#[include = "brands/*.svg"]
struct Icons;

// HugeIcons Pro may not be redistributed, so it lives in a private repo next to this one.
#[cfg(feature = "pro-icons")]
#[derive(rust_embed::RustEmbed)]
#[folder = "../../../piece-icons"]
#[prefix = "icons/"]
#[include = "stroke/*.svg"]
#[include = "solid/*.svg"]
#[include = "duotone/*.svg"]
#[include = "brands/*.svg"]
struct ProIcons;

// HugeIcons put `color="currentColor"` on the root element, which usvg can't parse and warns
// about on every load. gpui draws icons as masks, so the attribute does nothing anyway.
fn clean_svg(data: Cow<'static, [u8]>) -> Cow<'static, [u8]> {
    const ATTRIBUTE: &[u8] = br#" color="currentColor""#;
    let Some(at) = data
        .windows(ATTRIBUTE.len())
        .position(|window| window == ATTRIBUTE)
    else {
        return data;
    };
    let mut cleaned = data.into_owned();
    cleaned.drain(at..at + ATTRIBUTE.len());
    Cow::Owned(cleaned)
}

// Icons are asked for as `icons/<variant>/<name>.svg`. The Pro set has every variant, with a
// missing one falling back to Pro stroke. The free set only has one look, so it serves every
// variant. Brand logos come last in each set: they have one look too, and with Pro on its
// logos win over the public ones.
fn load_icon(variant: &str, name: &str) -> Option<Cow<'static, [u8]>> {
    load_pro_icon(variant, name).or_else(|| {
        ["free", "brands"]
            .into_iter()
            .find_map(|folder| Icons::get(&format!("icons/{folder}/{name}")))
            .map(|file| file.data)
    })
}

#[cfg(feature = "pro-icons")]
fn load_pro_icon(variant: &str, name: &str) -> Option<Cow<'static, [u8]>> {
    [variant, "stroke", "brands"]
        .into_iter()
        .find_map(|folder| ProIcons::get(&format!("icons/{folder}/{name}")))
        .map(|file| file.data)
}

#[cfg(not(feature = "pro-icons"))]
fn load_pro_icon(_variant: &str, _name: &str) -> Option<Cow<'static, [u8]>> {
    None
}

/// The library's fonts and icons. Pass it to `Application::with_assets`.
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some((variant, name)) = path
            .strip_prefix("icons/")
            .and_then(|rest| rest.split_once('/'))
        {
            return Ok(load_icon(variant, name).map(clean_svg));
        }
        Ok(Fonts::get(path).map(|file| file.data))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let files = Fonts::iter().chain(Icons::iter());
        #[cfg(feature = "pro-icons")]
        let files = files.chain(ProIcons::iter());
        Ok(files
            .filter(|file| file.starts_with(path))
            .map(|file| SharedString::from(file.into_owned()))
            .collect())
    }
}
