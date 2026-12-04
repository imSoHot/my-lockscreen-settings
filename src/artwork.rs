use image::{imageops, DynamicImage, ImageDecoder, ImageReader, RgbaImage};
use std::{error::Error, path::Path};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn load(path: &Path, label: &str) -> Result<DynamicImage> {
    let decode = || -> image::ImageResult<DynamicImage> {
        let mut decoder = ImageReader::open(path)?.with_guessed_format()?.into_decoder()?;
        let orientation = decoder.orientation()?;
        let mut image = DynamicImage::from_decoder(decoder)?;
        image.apply_orientation(orientation);
        Ok(image)
    };
    decode().map_err(|error| format!("无法读取{label}：{error}").into())
}

pub fn compose(background: &Path, logo: Option<&Path>) -> Result<RgbaImage> {
    let mut canvas = load(background, "背景图片")?.into_rgba8();
    if let Some(logo_path) = logo {
        let logo = load(logo_path, "LOGO 图片")?;
        let (width, height) = canvas.dimensions();
        let max_width = width / 4;
        if max_width == 0 {
            return Err("背景图片太窄，无法放置 LOGO。".into());
        }
        let right_margin = width / 50;
        let bottom_margin = height / 50;
        let logo = logo.resize(max_width, height - bottom_margin, imageops::FilterType::Lanczos3);
        let x = width - right_margin - logo.width();
        let y = height - bottom_margin - logo.height();
        imageops::overlay(&mut canvas, &logo, x.into(), y.into());
    }
    Ok(canvas)
}

pub fn apply_background(background: &Path, logo: Option<&Path>) -> Result<()> {
    if logo.is_none() {
        return crate::app::set_background(background);
    }
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("lockscreen.png");
    compose(background, logo)?.save(&path)?;
    crate::app::set_background(&path)
}

