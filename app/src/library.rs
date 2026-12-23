use fontdue::{Font, FontSettings};
use image::{Rgba, RgbaImage, imageops};
use slint::{Image, SharedString};
use std::{fs, hash::{Hash, Hasher}, io, path::{Path, PathBuf}};
use crate::BookItem;

const FONT_BYTES: &[u8] = include_bytes!("../assets/fonts/RobotoCondensed-Regular.ttf");

#[derive(Clone, Debug)]
pub struct BookRecord {
    pub title: String,
    pub author: String,
    pub path: PathBuf,
    pub bytes: u64,
}

pub fn scan_books(root: &Path) -> Vec<BookRecord> {
    let mut books = Vec::new();
    let Ok(entries) = fs::read_dir(root) else { return books; };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() { continue; }
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
        if !matches!(ext.as_str(), "epub" | "pdf" | "txt") { continue; }
        let title = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Untitled")
            .replace('_', " ").replace('-', " ");
        let bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
        books.push(BookRecord { title, author: String::new(), path, bytes });
    }
    books.sort_by(|a,b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    books
}

fn palette_for(title: &str) -> (u8,u8,u8) {
    let mut h = 0x811c9dc5u32;
    for b in title.bytes() { h ^= b as u32; h = h.wrapping_mul(0x01000193); }
    let palettes = [(74,91,75),(102,75,58),(63,79,92),(125,91,56),(83,83,72),(80,65,76),(54,78,79),(111,76,66)];
    palettes[(h as usize) % palettes.len()]
}

fn make_vertical_title(title: &str, cache: &Path) -> Result<Image, Box<dyn std::error::Error>> {
    fs::create_dir_all(cache)?;
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    title.hash(&mut hasher);
    let file = cache.join(format!("{:016x}.png", hasher.finish()));
    if !file.exists() {
        let font = Font::from_bytes(FONT_BYTES, FontSettings::default()).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("font load: {e}")))?;
        let scale = 26.0;
        let mut glyphs = Vec::new();
        let mut total_w = 0usize;
        let mut max_h = 0usize;
        for ch in title.chars() {
            let (metrics, bitmap) = font.rasterize(ch, scale);
            total_w += metrics.advance_width.ceil().max(1.0) as usize;
            max_h = max_h.max(metrics.height);
            glyphs.push((metrics, bitmap));
        }
        total_w = total_w.clamp(1, 1200);
        max_h = max_h.clamp(1, 128);
        let mut horizontal = RgbaImage::new(total_w as u32, max_h as u32);
        let mut x = 0i32;
        for (metrics, bitmap) in glyphs {
            let base_y = max_h as i32 - metrics.height as i32;
            for yy in 0..metrics.height {
                for xx in 0..metrics.width {
                    let alpha = bitmap[yy * metrics.width + xx];
                    if alpha == 0 { continue; }
                    let dx = x + metrics.xmin + xx as i32;
                    let dy = base_y + yy as i32;
                    if dx >= 0 && dy >= 0 && dx < total_w as i32 && dy < max_h as i32 {
                        horizontal.put_pixel(dx as u32, dy as u32, Rgba([24,24,21,alpha]));
                    }
                }
            }
            x += metrics.advance_width.ceil().max(1.0) as i32;
        }
        let rotated = imageops::rotate90(&horizontal);
        let scaled = imageops::resize(&rotated, 90, 560, imageops::FilterType::Lanczos3);
        scaled.save(&file)?;
    }
    Ok(Image::load_from_path(&file)?)
}

pub fn to_slint_items(records: &[BookRecord], root: &Path, cache: &Path) -> Vec<BookItem> {
    let visible_count = records.len().min(20);
    let split = visible_count.div_ceil(2);
    let mut x = 8.0f32;
    let mut items = Vec::with_capacity(visible_count);

    for (index, record) in records.iter().take(visible_count).enumerate() {
        // Each shelf row starts at the same left margin.
        if index == split {
            x = 8.0;
        }
        let (r,g,b) = palette_for(&record.title);
        let width = (22.0 + (record.bytes as f32 / (128.0 * 1024.0)).sqrt().min(42.0)).clamp(28.0, 64.0);
        let label = make_vertical_title(&record.title, cache).unwrap_or_default();
        let item = BookItem {
            title: SharedString::from(record.title.as_str()),
            author: SharedString::from(record.author.as_str()),
            spine_color: slint::Color::from_rgb_u8(r,g,b),
            spine_width: width,
            spine_height: 282.0,
            x_pos: x,
            title_image: label,
        };
        items.push(item);
        x += width + 2.0;
    }
    let _ = root;
    items
}
