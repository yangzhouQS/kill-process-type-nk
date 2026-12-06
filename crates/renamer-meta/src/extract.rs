/* extract.rs — 元标签提取实现 */

use renamer_core::meta::{MetaCategory, MetaTag, MetaValue, MetaValues};
use std::path::Path;

/// 提取元标签
pub fn extract(path: &Path, is_dir: bool, requested: &[MetaCategory]) -> MetaValues {
    let mut values = MetaValues::new();

    for cat in requested {
        match cat {
            MetaCategory::Date => {
                if let Ok(meta) = std::fs::metadata(path) {
                    if let Ok(modified) = meta.modified() {
                        let dt = chrono::DateTime::<chrono::Local>::from(modified);
                        let date_str = dt.format("%Y-%m-%d %H:%M:%S").to_string();
                        values.push((
                            MetaTag {
                                category: MetaCategory::Date,
                                name: "DateModified".into(),
                            },
                            MetaValue::Date(date_str),
                        ));
                    }
                }
            }
            MetaCategory::File => {
                if let Some(name) = path.file_name() {
                    let name_str = name.to_string_lossy().into_owned();
                    values.push((
                        MetaTag { category: MetaCategory::File, name: "FileName".into() },
                        MetaValue::Text(name_str),
                    ));
                }
                if let Ok(meta) = std::fs::metadata(path) {
                    values.push((
                        MetaTag { category: MetaCategory::File, name: "Size".into() },
                        MetaValue::Number(meta.len() as f64),
                    ));
                }
            }
            MetaCategory::Hash => {
                if let Ok(data) = std::fs::read(path) {
                    use sha2::{Digest, Sha256};
                    let sha256: String =
                        Sha256::digest(&data).iter().map(|b| format!("{b:02x}")).collect();
                    values.push((
                        MetaTag { category: MetaCategory::Hash, name: "SHA256".into() },
                        MetaValue::Text(sha256),
                    ));
                    use md5::Md5 as Md5Hash;
                    let md5: String =
                        Md5Hash::digest(&data).iter().map(|b| format!("{b:02x}")).collect();
                    values.push((
                        MetaTag { category: MetaCategory::Hash, name: "MD5".into() },
                        MetaValue::Text(md5),
                    ));
                    let crc = crc32fast::hash(&data);
                    values.push((
                        MetaTag { category: MetaCategory::Hash, name: "CRC32".into() },
                        MetaValue::Text(format!("{crc:08X}")),
                    ));
                }
            }
            MetaCategory::Image => {
                if let Ok((width, height)) = image::image_dimensions(path) {
                    values.push((
                        MetaTag { category: MetaCategory::Image, name: "Width".into() },
                        MetaValue::Number(width as f64),
                    ));
                    values.push((
                        MetaTag { category: MetaCategory::Image, name: "Height".into() },
                        MetaValue::Number(height as f64),
                    ));
                    values.push((
                        MetaTag {
                            category: MetaCategory::Image,
                            name: "WidthAndHeight".into(),
                        },
                        MetaValue::Text(format!("{width}x{height}")),
                    ));
                }
            }
            MetaCategory::Exif => {
                if let Ok(file) = std::fs::File::open(path) {
                    let mut bufreader = std::io::BufReader::new(&file);
                    if let Ok(exifdata) =
                        exif::Reader::new().read_from_container(&mut bufreader)
                    {
                        for field_name in ["DateTimeOriginal", "Model", "Make"] {
                            let tag_enum = match field_name {
                                "DateTimeOriginal" => exif::Tag::DateTimeOriginal,
                                "Model" => exif::Tag::Model,
                                "Make" => exif::Tag::Make,
                                _ => continue,
                            };
                            if let Some(tag) =
                                exifdata.get_field(tag_enum, exif::In::PRIMARY)
                            {
                                let val_str = tag.display_value().to_string();
                                values.push((
                                    MetaTag {
                                        category: MetaCategory::Exif,
                                        name: field_name.into(),
                                    },
                                    MetaValue::Text(val_str),
                                ));
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    values
}

/// 按 MetaTag 名称查找值
pub fn get_value<'a>(
    values: &'a MetaValues,
    category: &MetaCategory,
    name: &str,
) -> Option<&'a MetaValue> {
    values
        .iter()
        .find(|(tag, _)| tag.category == *category && tag.name == name)
        .map(|(_, v)| v)
}
