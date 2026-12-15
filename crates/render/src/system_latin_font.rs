//! AJS: installed Latin faces (Arial, Times New Roman, Tahoma, …) for fonts a PDF doesn't embed.
//!
//! AutoCAD and Office often write text in a TrueType font they don't embed, as a Type 0
//! `CIDFontType2` with `Identity-H` and often without `/ToUnicode`: each code is a glyph index in
//! the author's font (`ArialMT`, `Tahoma`, …). Only that font can read such codes. The standard
//! substitute reads Arial's and Times New Roman's first 258 glyphs by their Macintosh-order name
//! (hayro-interpret, #5889), so Vietnamese letters, whose glyphs lie past those (`Ơ` is 1130 in
//! Arial), drew nothing: "MẶT TRƯỚC TỦ ĐIỆN" showed as "M T TR C T".
//!
//! Like [`crate::system_font`] for CJK, this is a last resort for the viewer only
//! (`RenderConfig::system_fonts`, off for exports, printing and OCR): the face is read at runtime
//! from this machine and never embedded, shipped or copied, and `PDFCRAFT_SYSTEM_FONTS=0` turns
//! it off. Only fixed platform file names are tried, and a face is used only when its own
//! PostScript name is the one asked for: a PDF font name never becomes a path.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use craft_pdf::interpret::font::{FallbackFontQuery, FontData, FontQuery, StandardFont};
use skrifa::MetadataProvider as _;
use skrifa::string::StringId;

/// Larger files are not read: a font path is still untrusted input.
const MAX_BYTES: u64 = 32 << 20;

/// One installed face: the PostScript name it must carry, and its file names on Windows (and
/// Linux with the core fonts), then on macOS.
struct Face {
    postscript: &'static str,
    files: &'static [&'static str],
}

const fn face(postscript: &'static str, files: &'static [&'static str]) -> Face {
    Face { postscript, files }
}

/// The faces this module can draw with. Monotype's and Microsoft's faces that ship with Windows
/// and macOS; nothing of Adobe's (AGENTS.md §1.1).
const FACES: &[Face] = &[
    face("ArialMT", &["arial.ttf", "Arial.ttf"]),
    face("Arial-BoldMT", &["arialbd.ttf", "Arial Bold.ttf"]),
    face("Arial-ItalicMT", &["ariali.ttf", "Arial Italic.ttf"]),
    face("Arial-BoldItalicMT", &["arialbi.ttf", "Arial Bold Italic.ttf"]),
    face("TimesNewRomanPSMT", &["times.ttf", "Times New Roman.ttf"]),
    face("TimesNewRomanPS-BoldMT", &["timesbd.ttf", "Times New Roman Bold.ttf"]),
    face("TimesNewRomanPS-ItalicMT", &["timesi.ttf", "Times New Roman Italic.ttf"]),
    face("TimesNewRomanPS-BoldItalicMT", &["timesbi.ttf", "Times New Roman Bold Italic.ttf"]),
    face("CourierNewPSMT", &["cour.ttf", "Courier New.ttf"]),
    face("CourierNewPS-BoldMT", &["courbd.ttf", "Courier New Bold.ttf"]),
    face("CourierNewPS-ItalicMT", &["couri.ttf", "Courier New Italic.ttf"]),
    face("CourierNewPS-BoldItalicMT", &["courbi.ttf", "Courier New Bold Italic.ttf"]),
    face("Tahoma", &["tahoma.ttf", "Tahoma.ttf"]),
    face("Tahoma-Bold", &["tahomabd.ttf", "Tahoma Bold.ttf"]),
    face("Verdana", &["verdana.ttf", "Verdana.ttf"]),
    face("Verdana-Bold", &["verdanab.ttf", "Verdana Bold.ttf"]),
    face("Verdana-Italic", &["verdanai.ttf", "Verdana Italic.ttf"]),
    face("Verdana-BoldItalic", &["verdanaz.ttf", "Verdana Bold Italic.ttf"]),
    face("Calibri", &["calibri.ttf"]),
    face("Calibri-Bold", &["calibrib.ttf"]),
    face("Calibri-Italic", &["calibrii.ttf"]),
    face("Calibri-BoldItalic", &["calibriz.ttf"]),
    face("SegoeUI", &["segoeui.ttf"]),
    face("SegoeUI-Bold", &["segoeuib.ttf"]),
];

/// The installed face to draw `query` with, as `(data, face index)`. `None` when it is turned off,
/// the font is one this module doesn't know, or the face isn't installed.
pub(crate) fn fallback(query: &FontQuery) -> Option<(FontData, u32)> {
    if cfg!(target_arch = "wasm32") || std::env::var_os("PDFCRAFT_SYSTEM_FONTS").is_some_and(|v| v == "0") {
        return None;
    }
    let postscript = match query {
        FontQuery::Standard(standard) => standard_face(*standard)?,
        FontQuery::Fallback(f) => fallback_face(f)?,
    };
    installed(postscript)
}

/// The face hayro's standard substitute stands for. hayro chooses Helvetica for `Arial…` names and
/// Times for `Times…` names, so these draw with the installed Arial and Times New Roman, as other
/// viewers on Windows do. Symbol and ZapfDingbats keep the standard substitute.
fn standard_face(standard: StandardFont) -> Option<&'static str> {
    Some(match standard {
        StandardFont::Helvetica => "ArialMT",
        StandardFont::HelveticaBold => "Arial-BoldMT",
        StandardFont::HelveticaOblique => "Arial-ItalicMT",
        StandardFont::HelveticaBoldOblique => "Arial-BoldItalicMT",
        StandardFont::TimesRoman => "TimesNewRomanPSMT",
        StandardFont::TimesBold => "TimesNewRomanPS-BoldMT",
        StandardFont::TimesItalic => "TimesNewRomanPS-ItalicMT",
        StandardFont::TimesBoldItalic => "TimesNewRomanPS-BoldItalicMT",
        StandardFont::Courier => "CourierNewPSMT",
        StandardFont::CourierBold => "CourierNewPS-BoldMT",
        StandardFont::CourierOblique => "CourierNewPS-ItalicMT",
        StandardFont::CourierBoldOblique => "CourierNewPS-BoldItalicMT",
        _ => return None,
    })
}

/// The known face a non-embedded font names (`Tahoma`, `ABCDEF+Tahoma,Bold`, `Verdana-Bold`),
/// with its style from the name or, failing that, from the descriptor. A font of an Adobe CJK
/// collection is [`crate::system_font`]'s.
fn fallback_face(query: &FallbackFontQuery) -> Option<&'static str> {
    if query.character_collection.as_ref().is_some_and(|cc| cc.family.ucs2_cmap().is_some()) {
        return None;
    }
    let name = query.post_script_name.as_deref()?;
    let name = name.split_once('+').filter(|(prefix, _)| prefix.len() == 6).map_or(name, |(_, rest)| rest);
    let (family, style) = name.split_once([',', '-']).unwrap_or((name, ""));
    let style: String = style.chars().filter(|c| !matches!(c, ',' | '-' | ' ')).collect::<String>().to_ascii_lowercase();
    let style = style.strip_suffix("mt").unwrap_or(&style);
    // Another font of the family (`Arial-Black`, `Tahoma-Narrow`) is numbered its own way.
    if !["", "regular", "bold", "italic", "oblique", "bolditalic", "boldoblique"].contains(&style) {
        return None;
    }
    let bold = style.contains("bold") || (style.is_empty() && (query.is_bold || query.font_weight >= 600));
    let italic = style.contains("italic") || style.contains("oblique") || (style.is_empty() && query.is_italic);
    let family = family.strip_suffix("MT").unwrap_or(family).replace(' ', "");
    let wanted = |regular: &'static str, b: &'static str, i: &'static str, bi: &'static str| match (bold, italic) {
        (false, false) => regular,
        (true, false) => b,
        (false, true) => i,
        (true, true) => bi,
    };
    let lower = family.to_ascii_lowercase();
    Some(match lower.as_str() {
        "arial" => wanted("ArialMT", "Arial-BoldMT", "Arial-ItalicMT", "Arial-BoldItalicMT"),
        "timesnewroman" | "timesnewromanps" => {
            wanted("TimesNewRomanPSMT", "TimesNewRomanPS-BoldMT", "TimesNewRomanPS-ItalicMT", "TimesNewRomanPS-BoldItalicMT")
        }
        "couriernew" | "couriernewps" => wanted("CourierNewPSMT", "CourierNewPS-BoldMT", "CourierNewPS-ItalicMT", "CourierNewPS-BoldItalicMT"),
        "tahoma" => wanted("Tahoma", "Tahoma-Bold", "Tahoma", "Tahoma-Bold"),
        "verdana" => wanted("Verdana", "Verdana-Bold", "Verdana-Italic", "Verdana-BoldItalic"),
        "calibri" => wanted("Calibri", "Calibri-Bold", "Calibri-Italic", "Calibri-BoldItalic"),
        "segoeui" => wanted("SegoeUI", "SegoeUI-Bold", "SegoeUI", "SegoeUI-Bold"),
        _ => return None,
    })
}

/// The installed face whose PostScript name is `postscript`, read once for the whole process.
fn installed(postscript: &'static str) -> Option<(FontData, u32)> {
    type Found = HashMap<&'static str, Option<Arc<Vec<u8>>>>;
    static CACHE: Mutex<Option<Found>> = Mutex::new(None);
    let mut cache = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    let bytes = cache
        .get_or_insert_with(HashMap::new)
        .entry(postscript)
        .or_insert_with(|| {
            let face = FACES.iter().find(|f| f.postscript == postscript)?;
            let found = candidates(face).into_iter().find_map(|path| {
                let bytes = read_file(&path)?;
                names_face(&bytes, postscript).then(|| Arc::new(bytes))
            });
            if found.is_some() {
                log::info!("installed face for a font the PDF doesn't embed: {postscript}");
            }
            found
        })
        .clone()?;
    Some((bytes as FontData, 0))
}

/// Whether the first face of `bytes` parses and carries the PostScript name `postscript`.
fn names_face(bytes: &[u8], postscript: &str) -> bool {
    let Ok(font) = skrifa::FontRef::from_index(bytes, 0) else { return false };
    font.localized_strings(StringId::POSTSCRIPT_NAME).any(|n| n.chars().collect::<String>().eq_ignore_ascii_case(postscript))
}

/// The paths where `face` may be installed, in order: Windows' system and per-user Fonts folders;
/// macOS' supplemental and library folders; the Linux core-fonts folders.
fn candidates(face: &Face) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        let windir =
            std::env::var_os("WINDIR").or_else(|| std::env::var_os("SystemRoot")).map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
        dirs.push(windir.join("Fonts"));
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            dirs.push(PathBuf::from(local).join(r"Microsoft\Windows\Fonts"));
        }
    } else if cfg!(target_os = "macos") {
        dirs.extend(["/System/Library/Fonts/Supplemental", "/Library/Fonts", "/System/Library/Fonts"].map(PathBuf::from));
    } else {
        dirs.extend(["/usr/share/fonts/truetype/msttcorefonts", "/usr/share/fonts/msttcore", "/usr/share/fonts/TTF"].map(PathBuf::from));
    }
    dirs.iter().flat_map(|d| face.files.iter().map(move |f| d.join(f))).collect()
}

/// A regular file of at most [`MAX_BYTES`], or `None`.
fn read_file(path: &std::path::Path) -> Option<Vec<u8>> {
    use std::io::Read as _;
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_BYTES {
        return None;
    }
    let file = std::fs::File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES.saturating_add(1)).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= MAX_BYTES).then_some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use craft_pdf::interpret::hayro_cmap::{CharacterCollection, CidFamily};

    fn query(name: &str) -> FallbackFontQuery {
        FallbackFontQuery { post_script_name: Some(name.into()), ..FallbackFontQuery::default() }
    }

    /// Names as AutoCAD and Office write them select the face; other fonts and CJK collections
    /// are left to the other fallbacks.
    #[test]
    fn known_names_select_their_face() {
        for (name, face) in [
            ("Tahoma", "Tahoma"),
            ("ABCDEF+Tahoma,Bold", "Tahoma-Bold"),
            ("Tahoma-Bold", "Tahoma-Bold"),
            ("ArialMT", "ArialMT"),
            ("Arial,BoldItalic", "Arial-BoldItalicMT"),
            ("TimesNewRomanPS-BoldMT", "TimesNewRomanPS-BoldMT"),
            ("Verdana-Italic", "Verdana-Italic"),
            ("Segoe UI", "SegoeUI"),
        ] {
            assert_eq!(fallback_face(&query(name)), Some(face), "{name}");
        }
        for name in ["VNI-Helve", "ArialNarrow", "Arial-Black", "MyriadPro-Regular", "MinionPro"] {
            assert_eq!(fallback_face(&query(name)), None, "{name}");
        }
        let cjk = FallbackFontQuery {
            character_collection: Some(CharacterCollection { family: CidFamily::AdobeJapan1, supplement: 6 }),
            ..query("Tahoma")
        };
        assert_eq!(fallback_face(&cjk), None);
    }

    /// Every candidate is a fixed TrueType file name in a fixed folder, none of Adobe's.
    #[test]
    fn candidates_are_fixed_truetype_files_without_adobe_designs() {
        for face in FACES {
            for path in candidates(face) {
                assert!(path.is_absolute(), "{}", path.display());
                assert!(path.extension().is_some_and(|e| e == "ttf"), "{}", path.display());
                let name = path.to_string_lossy().to_lowercase();
                assert!(!["adobe", "minion", "myriad", "kozuka", "sourcehan"].iter().any(|b| name.contains(b)), "{name}");
            }
        }
    }

    /// A file that isn't the named face, or isn't a font, is not used.
    #[test]
    fn a_face_with_another_name_is_not_used() {
        let inter = include_bytes!("../../../assets/fonts/Inter-Regular.ttf");
        assert!(!names_face(inter, "ArialMT"));
        assert!(!names_face(b"not a font", "ArialMT"));
    }
}
