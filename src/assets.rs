use gpui::*;
use std::borrow::Cow; //Iconの管理

// Iconを使用するための初期化
#[derive(rust_embed::RustEmbed)]
#[folder = "assets"]
pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(asset) = Assets::get(path) {
            Ok(Some(asset.data))
        } else {
            Ok(None)
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let files: Vec<SharedString> = Self::iter()
            .filter(|p| p.starts_with(path))
            .map(|p| SharedString::from(p.to_string()))
            .collect();
        Ok(files)
    }
}
