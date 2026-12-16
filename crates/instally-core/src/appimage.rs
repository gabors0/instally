use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};

use backhand::{FilesystemReader, InnerNode, Node, SquashfsFileReader};
use thiserror::Error;

use crate::desktop::{DesktopEntryOptions, ParsedDesktopEntry, parse_desktop_entry};

const ELF_MAGIC: [u8; 4] = [0x7f, b'E', b'L', b'F'];
const APPIMAGE_TYPE2_MAGIC: [u8; 3] = [b'A', b'I', 0x02];
const SQUASHFS_LE_MAGIC: [u8; 4] = *b"hsqs";
const SQUASHFS_SUPERBLOCK_SIZE: usize = 96;
const MAX_FALLBACK_SCAN_BYTES: u64 = 32 * 1024 * 1024;
const SCAN_CHUNK_SIZE: usize = 64 * 1024;
const MAX_DESKTOP_FILE_BYTES: u64 = 1024 * 1024;
const MAX_ICON_FILE_BYTES: u64 = 10 * 1024 * 1024;
const MAX_SYMLINK_HOPS: usize = 16;

/// Errors returned when inspecting an AppImage file.
#[derive(Debug, Error)]
pub enum InspectError {
    #[error("I/O error while inspecting AppImage: {0}")]
    Io(#[from] std::io::Error),
    #[error("path is not a regular file: {0}")]
    NotAFile(PathBuf),
}

/// Detected image format of an extracted application icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconFormat {
    Svg,
    Png,
    Ico,
    Other,
}

impl IconFormat {
    /// Returns the conventional lowercase file extension for this format, if known.
    pub fn extension(self) -> Option<&'static str> {
        match self {
            Self::Svg => Some("svg"),
            Self::Png => Some("png"),
            Self::Ico => Some("ico"),
            Self::Other => None,
        }
    }
}

/// Icon bytes extracted statically from an AppImage's SquashFS payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedIcon {
    pub bytes: Vec<u8>,
    pub format: IconFormat,
    pub source_name: String,
}

/// Metadata statically extracted from an AppImage file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppImageInfo {
    pub source_path: PathBuf,
    pub file_name: String,
    pub file_size: u64,
    pub is_appimage_type2: bool,
    pub name: String,
    pub comment: String,
    pub generic_name: Option<String>,
    pub categories: Vec<String>,
    pub terminal: bool,
    pub startup_wm_class: Option<String>,
    pub mime_types: Vec<String>,
    pub icon: Option<ExtractedIcon>,
    pub extracted_from_squashfs: bool,
}

impl AppImageInfo {
    /// Builds default [`DesktopEntryOptions`] pre-populated from the inspected AppImage metadata.
    pub fn default_desktop_options(&self, default_categories: &[String]) -> DesktopEntryOptions {
        let categories = if self.categories.is_empty() {
            default_categories.to_vec()
        } else {
            self.categories.clone()
        };

        DesktopEntryOptions {
            enabled: true,
            name: self.name.clone(),
            comment: self.comment.clone(),
            categories,
            terminal: self.terminal,
            startup_wm_class: self.startup_wm_class.clone(),
            mime_types: self.mime_types.clone(),
            extra_args: String::new(),
            slug_override: None,
        }
    }
}

/// Returns `true` if `path` has a `.appimage` extension (case-insensitive) OR starts with
/// the ELF header `\x7fELF` and AppImage Type 2 magic `AI\x02` at bytes `8..11`.
pub fn is_likely_appimage(path: &Path) -> bool {
    if path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("appimage"))
    {
        return true;
    }

    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let mut header = [0u8; 11];
    if file.read_exact(&mut header).is_err() {
        return false;
    }

    has_appimage_type2_magic(&header)
}

fn has_appimage_type2_magic(header: &[u8]) -> bool {
    header.len() >= 11 && header[0..4] == ELF_MAGIC && header[8..11] == APPIMAGE_TYPE2_MAGIC
}

/// Validates a 96-byte SquashFS v4.0 little-endian superblock header.
fn is_valid_squashfs_v4_superblock(buf: &[u8]) -> bool {
    if buf.len() < SQUASHFS_SUPERBLOCK_SIZE {
        return false;
    }
    if buf[0..4] != SQUASHFS_LE_MAGIC {
        return false;
    }

    let s_major = u16::from_le_bytes([buf[28], buf[29]]);
    let s_minor = u16::from_le_bytes([buf[30], buf[31]]);
    if s_major != 4 || s_minor != 0 {
        return false;
    }

    let block_size = u32::from_le_bytes([buf[12], buf[13], buf[14], buf[15]]);
    let block_log = u16::from_le_bytes([buf[22], buf[23]]);
    if !(4096..=1_048_576).contains(&block_size) || !block_size.is_power_of_two() {
        return false;
    }
    if u32::from(block_log) != block_size.trailing_zeros() {
        return false;
    }

    true
}

/// Parses an ELF32 or ELF64 header (little-endian or big-endian) and computes
/// `e_shoff + e_shentsize * e_shnum`.
fn parse_elf_end_offset(header: &[u8]) -> Option<u64> {
    if header.len() < 52 || header[0..4] != ELF_MAGIC {
        return None;
    }

    let ei_class = header[4];
    let ei_data = header[5];
    let is_le = match ei_data {
        1 => true,
        2 => false,
        _ => return None,
    };

    let read_u16 = |off: usize| -> u16 {
        let bytes = [header[off], header[off + 1]];
        if is_le {
            u16::from_le_bytes(bytes)
        } else {
            u16::from_be_bytes(bytes)
        }
    };
    let read_u32 = |off: usize| -> u32 {
        let bytes = [
            header[off],
            header[off + 1],
            header[off + 2],
            header[off + 3],
        ];
        if is_le {
            u32::from_le_bytes(bytes)
        } else {
            u32::from_be_bytes(bytes)
        }
    };
    let read_u64 = |off: usize| -> u64 {
        let bytes = [
            header[off],
            header[off + 1],
            header[off + 2],
            header[off + 3],
            header[off + 4],
            header[off + 5],
            header[off + 6],
            header[off + 7],
        ];
        if is_le {
            u64::from_le_bytes(bytes)
        } else {
            u64::from_be_bytes(bytes)
        }
    };

    let (e_shoff, e_shentsize, e_shnum) = match ei_class {
        // ELF32
        1 => {
            let e_shoff = u64::from(read_u32(32));
            let e_shentsize = read_u16(46);
            let e_shnum = read_u16(48);
            (e_shoff, e_shentsize, e_shnum)
        }
        // ELF64
        2 => {
            if header.len() < 64 {
                return None;
            }
            let e_shoff = read_u64(40);
            let e_shentsize = read_u16(58);
            let e_shnum = read_u16(60);
            (e_shoff, e_shentsize, e_shnum)
        }
        _ => return None,
    };

    if e_shoff == 0 || e_shentsize == 0 || e_shnum == 0 {
        return None;
    }

    let sh_table_size = u64::from(e_shentsize).checked_mul(u64::from(e_shnum))?;
    e_shoff.checked_add(sh_table_size)
}

/// Locates the byte offset of an embedded SquashFS v4.0 filesystem in a seekable reader.
///
/// First parses the ELF32/ELF64 header (`e_shoff + e_shentsize * e_shnum`) and checks for a valid
/// SquashFS v4.0 superblock (`hsqs`, major=4, minor=0) at that offset. If section headers are
/// absent or do not point directly at `hsqs`, falls back to scanning forward for a valid
/// SquashFS v4.0 superblock.
pub fn find_squashfs_offset<R: Read + Seek>(reader: &mut R) -> Option<u64> {
    let file_len = reader.seek(SeekFrom::End(0)).ok()?;
    if file_len < SQUASHFS_SUPERBLOCK_SIZE as u64 {
        return None;
    }

    reader.seek(SeekFrom::Start(0)).ok()?;
    let mut header = [0u8; 64];
    let header_read = read_up_to(reader, &mut header).ok()?;

    if let Some(elf_end) = parse_elf_end_offset(&header[..header_read])
        && elf_end
            .checked_add(SQUASHFS_SUPERBLOCK_SIZE as u64)
            .is_some_and(|end| end <= file_len)
        && reader.seek(SeekFrom::Start(elf_end)).is_ok()
    {
        let mut sb = [0u8; SQUASHFS_SUPERBLOCK_SIZE];
        if reader.read_exact(&mut sb).is_ok() && is_valid_squashfs_v4_superblock(&sb) {
            return Some(elf_end);
        }
    }

    // Fallback: scan forward in overlapping chunks for a valid SquashFS v4.0 superblock.
    let scan_limit = file_len.min(MAX_FALLBACK_SCAN_BYTES);
    let overlap = SQUASHFS_SUPERBLOCK_SIZE - 1;
    let mut buf = vec![0u8; SCAN_CHUNK_SIZE + overlap];
    let mut file_pos: u64 = 0;
    let mut carry: usize = 0;

    reader.seek(SeekFrom::Start(0)).ok()?;

    while file_pos < scan_limit {
        let remaining = (scan_limit - file_pos) as usize;
        let to_read = remaining.min(SCAN_CHUNK_SIZE);
        let n = read_up_to(reader, &mut buf[carry..carry + to_read]).ok()?;
        if n == 0 {
            break;
        }

        let valid_len = carry + n;
        let chunk_base = file_pos - carry as u64;

        if valid_len >= SQUASHFS_SUPERBLOCK_SIZE {
            let max_start = valid_len - SQUASHFS_SUPERBLOCK_SIZE;
            let mut idx = 0;
            while idx <= max_start {
                if let Some(rel) = find_magic(&buf[idx..=max_start + 3], &SQUASHFS_LE_MAGIC) {
                    let candidate = idx + rel;
                    if candidate <= max_start
                        && is_valid_squashfs_v4_superblock(
                            &buf[candidate..candidate + SQUASHFS_SUPERBLOCK_SIZE],
                        )
                    {
                        return Some(chunk_base + candidate as u64);
                    }
                    idx = candidate + 1;
                } else {
                    break;
                }
            }
        }

        file_pos += n as u64;
        if valid_len > overlap {
            buf.copy_within(valid_len - overlap..valid_len, 0);
            carry = overlap;
        } else {
            carry = valid_len;
        }
    }

    None
}

fn find_magic(haystack: &[u8], needle: &[u8; 4]) -> Option<usize> {
    haystack.windows(4).position(|w| w == needle)
}

fn read_up_to<R: Read>(reader: &mut R, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut total = 0;
    while total < buf.len() {
        match reader.read(&mut buf[total..]) {
            Ok(0) => break,
            Ok(n) => total += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(total)
}

/// Statically inspects an AppImage file without ever executing it.
///
/// Extracts `.desktop` metadata and application icon from the embedded SquashFS archive when
/// present. If the file is not a Type 2 AppImage or SquashFS inspection fails, gracefully falls
/// back to deriving a clean application name from the filename.
pub fn inspect_appimage(path: &Path) -> Result<AppImageInfo, InspectError> {
    let meta = fs::metadata(path)?;
    if !meta.is_file() {
        return Err(InspectError::NotAFile(path.to_path_buf()));
    }

    let file_size = meta.len();
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("AppImage")
        .to_string();
    let fallback_name = clean_name_from_filename(&file_name);

    let mut file = File::open(path)?;
    let mut header = [0u8; 16];
    let header_len = read_up_to(&mut file, &mut header)?;
    let is_appimage_type2 = has_appimage_type2_magic(&header[..header_len]);

    let squashfs_offset = find_squashfs_offset(&mut file);

    if let Some(offset) = squashfs_offset
        && let Ok(fs_file) = File::open(path)
        && let Ok(fs_reader) =
            FilesystemReader::from_reader_with_offset(BufReader::new(fs_file), offset)
    {
        let (desktop_opt, icon) = extract_from_squashfs(&fs_reader);

        let (name, comment, generic_name, categories, terminal, startup_wm_class, mime_types) =
            match desktop_opt {
                Some(desktop) => {
                    let name = desktop
                        .name
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or_else(|| fallback_name.clone());
                    (
                        name,
                        desktop.comment.unwrap_or_default(),
                        desktop.generic_name,
                        desktop.categories,
                        desktop.terminal,
                        desktop.startup_wm_class,
                        desktop.mime_types,
                    )
                }
                None => (
                    fallback_name,
                    String::new(),
                    None,
                    Vec::new(),
                    false,
                    None,
                    Vec::new(),
                ),
            };

        return Ok(AppImageInfo {
            source_path: path.to_path_buf(),
            file_name,
            file_size,
            is_appimage_type2,
            name,
            comment,
            generic_name,
            categories,
            terminal,
            startup_wm_class,
            mime_types,
            icon,
            extracted_from_squashfs: true,
        });
    }

    Ok(AppImageInfo {
        source_path: path.to_path_buf(),
        file_name,
        file_size,
        is_appimage_type2,
        name: fallback_name,
        comment: String::new(),
        generic_name: None,
        categories: Vec::new(),
        terminal: false,
        startup_wm_class: None,
        mime_types: Vec::new(),
        icon: None,
        extracted_from_squashfs: false,
    })
}

fn extract_from_squashfs(
    fs: &FilesystemReader<'_>,
) -> (Option<ParsedDesktopEntry>, Option<ExtractedIcon>) {
    let mut node_map: HashMap<PathBuf, &Node<SquashfsFileReader>> = HashMap::new();
    for node in fs.files() {
        node_map.insert(normalize_virtual_path(Path::new("/"), &node.fullpath), node);
    }

    let desktop_entry = find_desktop_entry(fs, &node_map);
    let icon_key = desktop_entry
        .as_ref()
        .and_then(|entry| entry.icon.as_deref());
    let icon = find_icon(fs, &node_map, icon_key);

    (desktop_entry, icon)
}

fn normalize_virtual_path(base_dir: &Path, target: &Path) -> PathBuf {
    let mut out = if target.is_absolute() {
        PathBuf::from("/")
    } else {
        let mut base = PathBuf::from("/");
        for comp in base_dir.components() {
            if let Component::Normal(c) = comp {
                base.push(c);
            }
        }
        base
    };

    for comp in target.components() {
        match comp {
            Component::RootDir | Component::CurDir | Component::Prefix(_) => {}
            Component::ParentDir => {
                out.pop();
                if out.as_os_str().is_empty() {
                    out.push("/");
                }
            }
            Component::Normal(c) => out.push(c),
        }
    }

    out
}

/// Safely resolves a path inside the SquashFS archive, following symlinks without infinite loops.
fn resolve_squashfs_file<'a>(
    node_map: &HashMap<PathBuf, &'a Node<SquashfsFileReader>>,
    start_path: &Path,
) -> Option<(PathBuf, &'a SquashfsFileReader)> {
    let mut current = normalize_virtual_path(Path::new("/"), start_path);
    let mut visited = HashSet::new();

    for _ in 0..=MAX_SYMLINK_HOPS {
        if !visited.insert(current.clone()) {
            return None;
        }

        let node = node_map.get(&current)?;
        match &node.inner {
            InnerNode::File(file) => return Some((current, file)),
            InnerNode::Symlink(sym) => {
                let parent = current.parent().unwrap_or_else(|| Path::new("/"));
                current = normalize_virtual_path(parent, &sym.link);
            }
            _ => return None,
        }
    }

    None
}

fn read_squashfs_file_bytes(
    fs: &FilesystemReader<'_>,
    file: &SquashfsFileReader,
    max_bytes: u64,
) -> Option<Vec<u8>> {
    if file.file_len() as u64 > max_bytes {
        return None;
    }

    let mut reader = fs.file(file).reader().take(max_bytes + 1);
    let mut buf = Vec::with_capacity(file.file_len().min(max_bytes as usize));
    reader.read_to_end(&mut buf).ok()?;
    if buf.len() as u64 > max_bytes {
        return None;
    }
    Some(buf)
}

fn find_desktop_entry(
    fs: &FilesystemReader<'_>,
    node_map: &HashMap<PathBuf, &Node<SquashfsFileReader>>,
) -> Option<ParsedDesktopEntry> {
    let mut root_candidates: Vec<&PathBuf> = node_map
        .keys()
        .filter(|path| {
            path.parent() == Some(Path::new("/"))
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("desktop"))
        })
        .collect();
    root_candidates.sort();

    for candidate in root_candidates {
        if let Some((_, file)) = resolve_squashfs_file(node_map, candidate)
            && let Some(bytes) = read_squashfs_file_bytes(fs, file, MAX_DESKTOP_FILE_BYTES)
        {
            let text = String::from_utf8_lossy(&bytes);
            return Some(parse_desktop_entry(&text));
        }
    }

    let mut fallback_candidates: Vec<&PathBuf> = node_map
        .keys()
        .filter(|path| {
            path.parent() == Some(Path::new("/usr/share/applications"))
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("desktop"))
        })
        .collect();
    fallback_candidates.sort();

    for candidate in fallback_candidates {
        if let Some((_, file)) = resolve_squashfs_file(node_map, candidate)
            && let Some(bytes) = read_squashfs_file_bytes(fs, file, MAX_DESKTOP_FILE_BYTES)
        {
            let text = String::from_utf8_lossy(&bytes);
            return Some(parse_desktop_entry(&text));
        }
    }

    None
}

fn extract_icon_at(
    fs: &FilesystemReader<'_>,
    node_map: &HashMap<PathBuf, &Node<SquashfsFileReader>>,
    path: &Path,
) -> Option<ExtractedIcon> {
    let (resolved_path, file) = resolve_squashfs_file(node_map, path)?;
    let bytes = read_squashfs_file_bytes(fs, file, MAX_ICON_FILE_BYTES)?;
    if bytes.is_empty() {
        return None;
    }

    let source_name = resolved_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(".DirIcon")
        .to_string();
    let format = detect_icon_format(&bytes, Some(&resolved_path));

    Some(ExtractedIcon {
        bytes,
        format,
        source_name,
    })
}

fn find_icon(
    fs: &FilesystemReader<'_>,
    node_map: &HashMap<PathBuf, &Node<SquashfsFileReader>>,
    desktop_icon: Option<&str>,
) -> Option<ExtractedIcon> {
    // 1. Check /.DirIcon first (resolving symlinks inside the archive).
    if let Some(icon) = extract_icon_at(fs, node_map, Path::new("/.DirIcon")) {
        return Some(icon);
    }

    // 2. Check named icon from .desktop `Icon=` field at root and in hicolor/pixmaps.
    if let Some(icon_name) = desktop_icon.map(str::trim).filter(|s| !s.is_empty()) {
        let trimmed = icon_name.trim_start_matches('/');
        let base_name = Path::new(trimmed)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(trimmed);

        let direct_candidates = [
            PathBuf::from(format!("/{trimmed}.svg")),
            PathBuf::from(format!("/{trimmed}.png")),
            PathBuf::from(format!("/{trimmed}.ico")),
            PathBuf::from(format!("/{trimmed}")),
            PathBuf::from(format!("/{base_name}.svg")),
            PathBuf::from(format!("/{base_name}.png")),
            PathBuf::from(format!("/{base_name}.ico")),
            PathBuf::from(format!("/{base_name}")),
        ];

        for candidate in &direct_candidates {
            if let Some(icon) = extract_icon_at(fs, node_map, candidate) {
                return Some(icon);
            }
        }

        if let Some(icon) = find_best_hicolor_icon(fs, node_map, Some(base_name)) {
            return Some(icon);
        }

        for ext in ["svg", "png", "ico"] {
            let pixmap = PathBuf::from(format!("/usr/share/pixmaps/{base_name}.{ext}"));
            if let Some(icon) = extract_icon_at(fs, node_map, &pixmap) {
                return Some(icon);
            }
        }
    }

    // 3. Fallback: root SVG/PNG icons, then any hicolor icon (preferring SVG or largest PNG).
    let mut root_svgs: Vec<&PathBuf> = node_map
        .keys()
        .filter(|p| {
            p.parent() == Some(Path::new("/"))
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("svg"))
        })
        .collect();
    root_svgs.sort();
    for svg in root_svgs {
        if let Some(icon) = extract_icon_at(fs, node_map, svg) {
            return Some(icon);
        }
    }

    let mut root_pngs: Vec<(usize, &PathBuf)> = node_map
        .keys()
        .filter(|p| {
            p.parent() == Some(Path::new("/"))
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("png"))
        })
        .filter_map(|p| resolve_squashfs_file(node_map, p).map(|(_, f)| (f.file_len(), p)))
        .collect();
    root_pngs.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
    for (_, png) in root_pngs {
        if let Some(icon) = extract_icon_at(fs, node_map, png) {
            return Some(icon);
        }
    }

    find_best_hicolor_icon(fs, node_map, None)
}

fn find_best_hicolor_icon(
    fs: &FilesystemReader<'_>,
    node_map: &HashMap<PathBuf, &Node<SquashfsFileReader>>,
    name_filter: Option<&str>,
) -> Option<ExtractedIcon> {
    let hicolor_prefix = Path::new("/usr/share/icons/hicolor");

    let mut svg_candidates: Vec<&PathBuf> = Vec::new();
    let mut png_candidates: Vec<(u32, usize, &PathBuf)> = Vec::new();

    for path in node_map.keys() {
        if !path.starts_with(hicolor_prefix) {
            continue;
        }

        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };

        if let Some(expected) = name_filter {
            let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let file_stem = path.file_stem().and_then(|n| n.to_str()).unwrap_or("");
            if file_stem != expected && file_name != expected {
                continue;
            }
        }

        if ext.eq_ignore_ascii_case("svg") {
            svg_candidates.push(path);
        } else if ext.eq_ignore_ascii_case("png")
            && let Some((_, file)) = resolve_squashfs_file(node_map, path)
        {
            let res = parse_hicolor_resolution(path);
            png_candidates.push((res, file.file_len(), path));
        }
    }

    svg_candidates.sort();
    for svg in svg_candidates {
        if let Some(icon) = extract_icon_at(fs, node_map, svg) {
            return Some(icon);
        }
    }

    // Prefer highest resolution directory, then largest file size, then deterministic path order.
    png_candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)).then_with(|| a.2.cmp(b.2)));
    for (_, _, png) in png_candidates {
        if let Some(icon) = extract_icon_at(fs, node_map, png) {
            return Some(icon);
        }
    }

    None
}

fn parse_hicolor_resolution(path: &Path) -> u32 {
    for comp in path.components() {
        if let Component::Normal(s) = comp
            && let Some(text) = s.to_str()
            && let Some((w, h)) = text.split_once('x')
            && let (Ok(wv), Ok(hv)) = (w.parse::<u32>(), h.parse::<u32>())
        {
            return wv.max(hv);
        }
    }
    0
}

/// Detects [`IconFormat`] from magic bytes, falling back to file extension.
pub fn detect_icon_format(bytes: &[u8], path: Option<&Path>) -> IconFormat {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return IconFormat::Png;
    }

    if bytes.starts_with(&[0x00, 0x00, 0x01, 0x00]) {
        return IconFormat::Ico;
    }

    let prefix_len = bytes.len().min(1024);
    if let Ok(text) = std::str::from_utf8(&bytes[..prefix_len]) {
        let trimmed = text.trim_start_matches('\u{feff}').trim_start();
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("<svg")
            || lower.starts_with("<!doctype svg")
            || (lower.starts_with("<?xml") && lower.contains("<svg"))
        {
            return IconFormat::Svg;
        }
    }

    if let Some(ext) = path.and_then(|p| p.extension()).and_then(|e| e.to_str()) {
        if ext.eq_ignore_ascii_case("svg") {
            return IconFormat::Svg;
        }
        if ext.eq_ignore_ascii_case("png") {
            return IconFormat::Png;
        }
        if ext.eq_ignore_ascii_case("ico") {
            return IconFormat::Ico;
        }
    }

    IconFormat::Other
}

/// Derives a human-friendly application name from an AppImage filename.
///
/// Examples:
/// - `Obsidian-1.7.7-x86_64.AppImage` -> `Obsidian`
/// - `My_Cool_App.AppImage` -> `My Cool App`
pub fn clean_name_from_filename(file_name: &str) -> String {
    let mut stem = file_name.trim();

    if let Some(idx) = stem.rfind('.') {
        let ext = &stem[idx + 1..];
        if ext.eq_ignore_ascii_case("appimage") {
            stem = &stem[..idx];
        }
    }

    let mut working = stem.to_string();

    loop {
        let stripped = strip_trailing_arch_or_platform(&working)
            .or_else(|| strip_trailing_version(&working));
        match stripped {
            Some(next) if !next.is_empty() && next.len() < working.len() => {
                working = next;
            }
            _ => break,
        }
    }

    let cleaned = working
        .chars()
        .map(|c| if c == '_' || c == '-' { ' ' } else { c })
        .collect::<String>();

    let collapsed: String = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        if stem.is_empty() {
            "AppImage".to_string()
        } else {
            stem.to_string()
        }
    } else {
        collapsed
    }
}

fn strip_trailing_arch_or_platform(s: &str) -> Option<String> {
    const SUFFIXES: &[&str] = &[
        "x86_64",
        "x86-64",
        "amd64",
        "x64",
        "aarch64",
        "arm64",
        "armv7l",
        "armhf",
        "i386",
        "i686",
        "x86",
        "linux-gnu",
        "linux",
    ];

    let lower = s.to_ascii_lowercase();
    for suffix in SUFFIXES {
        if lower.ends_with(suffix) {
            let cut = s.len() - suffix.len();
            if cut > 0 {
                let sep = s.as_bytes()[cut - 1];
                if sep == b'-' || sep == b'_' || sep == b'.' {
                    return Some(s[..cut - 1].to_string());
                }
            }
        }
    }
    None
}

fn strip_trailing_version(s: &str) -> Option<String> {
    // Strip trailing prerelease tag attached to a version like `-1.2.3-beta.1` or `-1.2.3-rc1`
    // as well as plain `-1.7.7`, `_v2.0.1`, `-2026.12.01`.
    let bytes = s.as_bytes();
    let mut sep_positions = Vec::new();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'-' || b == b'_' {
            sep_positions.push(i);
        }
    }

    // Check up to the last two separators (e.g. `App-1.2.3-beta1` -> try `-1.2.3-beta1`, then `-beta1`)
    for &pos in sep_positions.iter().rev().take(2) {
        if pos == 0 {
            continue;
        }
        let tail = &s[pos + 1..];
        if looks_like_version_token(tail) {
            return Some(s[..pos].to_string());
        }
    }

    None
}

fn looks_like_version_token(token: &str) -> bool {
    let t = token
        .strip_prefix('v')
        .or_else(|| token.strip_prefix('V'))
        .unwrap_or(token);
    if t.is_empty() || !t.as_bytes()[0].is_ascii_digit() {
        return false;
    }

    // Require at least one dot (e.g., `1.7.7`, `2.0`, `1.2.3-rc1`) or leading `v` + digits (`v2`)
    let has_v_prefix = token.starts_with('v') || token.starts_with('V');
    let has_dot = t.contains('.');
    if !has_dot && !has_v_prefix {
        return false;
    }

    // Main numeric/dotted portion before any prerelease `-` / `+`
    let core = t.split(['-', '+']).next().unwrap_or("");
    !core.is_empty()
        && core
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.')
        && core.chars().any(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;
    use backhand::{FilesystemWriter, NodeHeader};
    use std::io::{Cursor, Write};
    use tempfile::tempdir;

    /// Builds a minimal valid ELF64 little-endian header with `AI\x02` magic at `8..11`
    /// whose `e_shoff + e_shentsize * e_shnum` equals `elf_size`.
    fn build_minimal_elf64_stub(elf_size: usize) -> Vec<u8> {
        assert!(elf_size >= 64);
        let mut elf = vec![0u8; elf_size];
        // ELF magic + 64-bit + little-endian + version 1
        elf[0..4].copy_from_slice(&ELF_MAGIC);
        elf[4] = 2; // ELFCLASS64
        elf[5] = 1; // ELFDATA2LSB
        elf[6] = 1; // EV_CURRENT
        // AppImage Type 2 magic at bytes 8..11
        elf[8..11].copy_from_slice(&APPIMAGE_TYPE2_MAGIC);

        let e_shentsize: u16 = 64;
        let e_shnum: u16 = 1;
        let e_shoff: u64 = (elf_size - usize::from(e_shentsize) * usize::from(e_shnum)) as u64;

        elf[40..48].copy_from_slice(&e_shoff.to_le_bytes());
        elf[58..60].copy_from_slice(&e_shentsize.to_le_bytes());
        elf[60..62].copy_from_slice(&e_shnum.to_le_bytes());
        elf
    }

    fn build_test_squashfs(
        desktop_path: &str,
        desktop_contents: &str,
        svg_path: &str,
        svg_contents: &[u8],
        diricon_symlink_target: Option<&str>,
    ) -> Vec<u8> {
        let mut writer = FilesystemWriter::default();
        let header = NodeHeader::default();

        if let Some(parent) = Path::new(desktop_path).parent()
            && !parent.as_os_str().is_empty()
        {
            writer.push_dir_all(parent, header).unwrap();
        }
        writer
            .push_file(Cursor::new(desktop_contents.as_bytes()), desktop_path, header)
            .unwrap();

        if let Some(parent) = Path::new(svg_path).parent()
            && !parent.as_os_str().is_empty()
        {
            writer.push_dir_all(parent, header).unwrap();
        }
        writer
            .push_file(Cursor::new(svg_contents), svg_path, header)
            .unwrap();
        if let Some(target) = diricon_symlink_target {
            writer.push_symlink(target, ".DirIcon", header).unwrap();
        }

        let mut out = Cursor::new(Vec::new());
        writer.write(&mut out).unwrap();
        out.into_inner()
    }

    #[test]
    fn clean_name_from_filename_cases() {
        assert_eq!(
            clean_name_from_filename("Obsidian-1.7.7-x86_64.AppImage"),
            "Obsidian"
        );
        assert_eq!(
            clean_name_from_filename("My_Cool_App.AppImage"),
            "My Cool App"
        );
        assert_eq!(
            clean_name_from_filename("krita-5.2.6-linux-amd64.appimage"),
            "krita"
        );
        assert_eq!(
            clean_name_from_filename("Tool_v2.3.0-beta.1_aarch64.AppImage"),
            "Tool"
        );
        assert_eq!(clean_name_from_filename("2048.AppImage"), "2048");
    }

    #[test]
    fn inspect_real_elf64_squashfs_appimage_with_diricon_symlink() {
        let dir = tempdir().unwrap();
        let appimage_path = dir.path().join("Obsidian-1.7.7-x86_64.AppImage");

        let desktop = "\
[Desktop Entry]
Type=Application
Name=Obsidian
Name[de]=Obsidian DE
Comment=A second brain, for you, forever.
GenericName=Knowledge Base
Icon=obsidian
Categories=Office;Utility;
Terminal=false
StartupWMClass=obsidian
MimeType=x-scheme-handler/obsidian;
";
        let svg = b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 64 64\"><circle cx=\"32\" cy=\"32\" r=\"30\"/></svg>";

        let elf_stub = build_minimal_elf64_stub(256);
        let sqfs = build_test_squashfs(
            "obsidian.desktop",
            desktop,
            "usr/share/icons/hicolor/scalable/apps/obsidian.svg",
            svg,
            Some("usr/share/icons/hicolor/scalable/apps/obsidian.svg"),
        );

        let mut file = File::create(&appimage_path).unwrap();
        file.write_all(&elf_stub).unwrap();
        file.write_all(&sqfs).unwrap();
        file.sync_all().unwrap();

        assert!(is_likely_appimage(&appimage_path));

        // Verify find_squashfs_offset locates the exact ELF end offset.
        let mut read_file = File::open(&appimage_path).unwrap();
        assert_eq!(find_squashfs_offset(&mut read_file), Some(256));

        let info = inspect_appimage(&appimage_path).unwrap();
        assert!(info.is_appimage_type2);
        assert!(info.extracted_from_squashfs);
        assert_eq!(info.name, "Obsidian");
        assert_eq!(info.comment, "A second brain, for you, forever.");
        assert_eq!(info.generic_name.as_deref(), Some("Knowledge Base"));
        assert_eq!(info.categories, vec!["Office", "Utility"]);
        assert!(!info.terminal);
        assert_eq!(info.startup_wm_class.as_deref(), Some("obsidian"));
        assert_eq!(info.mime_types, vec!["x-scheme-handler/obsidian"]);

        let icon = info.icon.as_ref().expect("icon should be extracted");
        assert_eq!(icon.format, IconFormat::Svg);
        assert_eq!(icon.bytes, svg);
        assert_eq!(icon.source_name, "obsidian.svg");

        let opts = info.default_desktop_options(&["Utility".into()]);
        assert_eq!(opts.name, "Obsidian");
        assert_eq!(opts.categories, vec!["Office", "Utility"]);
    }

    #[test]
    fn find_squashfs_offset_fallback_scan_when_elf_section_headers_absent() {
        // ELF64 with e_shoff = 0 (stripped section headers), followed by padding and SquashFS.
        let mut blob = vec![0u8; 320];
        blob[0..4].copy_from_slice(&ELF_MAGIC);
        blob[4] = 2; // ELF64
        blob[5] = 1; // LE
        blob[8..11].copy_from_slice(&APPIMAGE_TYPE2_MAGIC);

        let png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDRfake";
        let sqfs = build_test_squashfs(
            "usr/share/applications/demo.desktop",
            "[Desktop Entry]\nName=Demo App\nIcon=demo\n",
            "usr/share/icons/hicolor/256x256/apps/demo.png",
            png,
            None,
        );
        blob.extend_from_slice(&sqfs);

        let mut cursor = Cursor::new(&blob);
        assert_eq!(find_squashfs_offset(&mut cursor), Some(320));

        // Also verify inspection works end-to-end with fallback desktop path + hicolor PNG lookup.
        let dir = tempdir().unwrap();
        let path = dir.path().join("demo-bin");
        fs::write(&path, &blob).unwrap();

        // No .AppImage extension, yet detected via ELF + AI\x02 magic!
        assert!(is_likely_appimage(&path));

        let info = inspect_appimage(&path).unwrap();
        assert!(info.extracted_from_squashfs);
        assert_eq!(info.name, "Demo App");
        let icon = info.icon.as_ref().expect("hicolor PNG icon should be found");
        assert_eq!(icon.format, IconFormat::Png);
        assert_eq!(icon.bytes, png);
        assert_eq!(icon.source_name, "demo.png");
    }

    #[test]
    fn inspect_gracefully_falls_back_for_non_squashfs_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("My_Cool_App-2.4.1-x86_64.AppImage");
        fs::write(&path, b"not an elf or squashfs payload").unwrap();

        assert!(is_likely_appimage(&path));

        let info = inspect_appimage(&path).unwrap();
        assert!(!info.is_appimage_type2);
        assert!(!info.extracted_from_squashfs);
        assert_eq!(info.name, "My Cool App");
        assert!(info.icon.is_none());

        let defaults = info.default_desktop_options(&["Utility".into()]);
        assert_eq!(defaults.categories, vec!["Utility"]);
    }

    #[test]
    fn symlink_loop_in_squashfs_does_not_hang() {
        let mut writer = FilesystemWriter::default();
        let header = NodeHeader::default();
        writer.push_symlink("b.svg", ".DirIcon", header).unwrap();
        writer.push_symlink(".DirIcon", "b.svg", header).unwrap();
        writer
            .push_file(
                Cursor::new(b"[Desktop Entry]\nName=LoopTest\n"),
                "loop.desktop",
                header,
            )
            .unwrap();

        let mut out = Cursor::new(Vec::new());
        writer.write(&mut out).unwrap();

        let dir = tempdir().unwrap();
        let path = dir.path().join("Loop.AppImage");
        let mut full = build_minimal_elf64_stub(128);
        full.extend_from_slice(&out.into_inner());
        fs::write(&path, full).unwrap();

        let info = inspect_appimage(&path).unwrap();
        assert!(info.extracted_from_squashfs);
        assert_eq!(info.name, "LoopTest");
        assert!(info.icon.is_none());
    }

    #[test]
    fn elf32_big_endian_and_icon_format_detection() {
        let mut elf32_be = vec![0u8; 128];
        elf32_be[0..4].copy_from_slice(&ELF_MAGIC);
        elf32_be[4] = 1; // ELFCLASS32
        elf32_be[5] = 2; // ELFDATA2MSB (big-endian)
        let e_shoff: u32 = 88;
        let e_shentsize: u16 = 40;
        let e_shnum: u16 = 1;
        elf32_be[32..36].copy_from_slice(&e_shoff.to_be_bytes());
        elf32_be[46..48].copy_from_slice(&e_shentsize.to_be_bytes());
        elf32_be[48..50].copy_from_slice(&e_shnum.to_be_bytes());

        assert_eq!(parse_elf_end_offset(&elf32_be), Some(128));

        assert_eq!(
            detect_icon_format(b"\x89PNG\r\n\x1a\nrest", None),
            IconFormat::Png
        );
        assert_eq!(
            detect_icon_format(b"<?xml version=\"1.0\"?><svg></svg>", None),
            IconFormat::Svg
        );
        assert_eq!(
            detect_icon_format(&[0x00, 0x00, 0x01, 0x00, 0x01, 0x00], None),
            IconFormat::Ico
        );
        assert_eq!(
            detect_icon_format(b"opaque", Some(Path::new("icon.svg"))),
            IconFormat::Svg
        );
        assert_eq!(detect_icon_format(b"opaque", None), IconFormat::Other);
    }
}
