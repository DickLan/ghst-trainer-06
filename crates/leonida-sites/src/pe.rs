//! The little of a PE image's layout the scans need: its size and its sections. Read from the image's headers,
//! which are the same at the start of the file and at the start of the mapped image.

/// `IMAGE_SCN_MEM_EXECUTE`: a section of code.
pub const SCN_MEM_EXECUTE: u32 = 0x2000_0000;

/// The most bytes of headers [`ImageInfo::parse`] reads of an image: its first page.
pub const HEADERS_LEN: usize = 0x1000;

/// `IMAGE_NT_OPTIONAL_HDR64_MAGIC`.
const PE32_PLUS: u16 = 0x20B;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionInfo {
    pub name: String,
    pub rva: u32,
    pub virtual_size: u32,
    pub file_offset: u32,
    pub file_size: u32,
    pub characteristics: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageInfo {
    pub size_of_image: u32,
    /// The file header's `TimeDateStamp`: which build of the title this is (1.0.2.1 is `0x6AF783D4`).
    pub timestamp: u32,
    /// `IMAGE_FILE_DLL` is set: a DLL, not the title's executable.
    pub is_dll: bool,
    pub sections: Vec<SectionInfo>,
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

impl ImageInfo {
    /// The layout of a 64-bit PE image whose headers `bytes` begins with; `None` if they do not read as one.
    pub fn parse(bytes: &[u8]) -> Option<ImageInfo> {
        if bytes.get(..2)? != b"MZ" {
            return None;
        }
        let nt = u32_at(bytes, 0x3C)? as usize;
        if bytes.get(nt..nt + 4)? != b"PE\0\0" {
            return None;
        }
        let file_header = nt + 4;
        let sections = usize::from(u16_at(bytes, file_header + 2)?);
        let is_dll = u16_at(bytes, file_header + 18)? & 0x2000 != 0;
        let timestamp = u32_at(bytes, file_header + 4)?;
        let optional_size = usize::from(u16_at(bytes, file_header + 16)?);
        let optional = file_header + 20;
        if u16_at(bytes, optional)? != PE32_PLUS {
            return None;
        }
        let size_of_image = u32_at(bytes, optional + 56)?;
        let table = optional + optional_size;
        let sections = (0..sections)
            .map(|i| {
                let s = table + i * 40;
                let raw = bytes.get(s..s + 8)?;
                let name = String::from_utf8_lossy(raw.split(|&c| c == 0).next().unwrap_or(raw))
                    .into_owned();
                Some(SectionInfo {
                    name,
                    virtual_size: u32_at(bytes, s + 8)?,
                    rva: u32_at(bytes, s + 12)?,
                    file_size: u32_at(bytes, s + 16)?,
                    file_offset: u32_at(bytes, s + 20)?,
                    characteristics: u32_at(bytes, s + 36)?,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        Some(ImageInfo {
            size_of_image,
            timestamp,
            is_dll,
            sections,
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Headers of a 64-bit image of `size` bytes with these (name, rva, virtual size, characteristics) sections.
    pub(crate) fn headers(size: u32, sections: &[(&str, u32, u32, u32)]) -> Vec<u8> {
        let mut b = vec![0u8; 0x400];
        b[..2].copy_from_slice(b"MZ");
        b[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        b[0x80..0x84].copy_from_slice(b"PE\0\0");
        b[0x86..0x88].copy_from_slice(&(sections.len() as u16).to_le_bytes());
        b[0x88..0x8C].copy_from_slice(&0x6AF7_83D4u32.to_le_bytes());
        b[0x94..0x96].copy_from_slice(&0xF0u16.to_le_bytes());
        b[0x98..0x9A].copy_from_slice(&PE32_PLUS.to_le_bytes());
        b[0x98 + 56..0x98 + 60].copy_from_slice(&size.to_le_bytes());
        for (i, &(name, rva, len, flags)) in sections.iter().enumerate() {
            let s = 0x98 + 0xF0 + i * 40;
            b[s..s + name.len()].copy_from_slice(name.as_bytes());
            b[s + 8..s + 12].copy_from_slice(&len.to_le_bytes());
            b[s + 12..s + 16].copy_from_slice(&rva.to_le_bytes());
            b[s + 16..s + 20].copy_from_slice(&len.to_le_bytes());
            b[s + 20..s + 24].copy_from_slice(&rva.to_le_bytes());
            b[s + 36..s + 40].copy_from_slice(&flags.to_le_bytes());
        }
        b
    }

    #[test]
    fn the_headers_give_the_size_and_the_sections() {
        let b = headers(
            0x5000,
            &[
                (".text", 0x1000, 0x2345, SCN_MEM_EXECUTE | 0x20),
                (".pdata", 0x4000, 0x30, 0x4000_0040),
            ],
        );
        let info = ImageInfo::parse(&b).unwrap();
        assert_eq!(info.size_of_image, 0x5000);
        assert_eq!(info.timestamp, 0x6AF7_83D4);
        assert_eq!(info.sections.len(), 2);
        assert_eq!(info.sections[0].name, ".text");
        assert_eq!(
            (info.sections[0].rva, info.sections[0].virtual_size),
            (0x1000, 0x2345)
        );
        assert!(info.sections[0].characteristics & SCN_MEM_EXECUTE != 0);
        assert!(!info.is_dll);
        let mut dll = b.clone();
        dll[0x96..0x98].copy_from_slice(&0x2022u16.to_le_bytes());
        assert!(ImageInfo::parse(&dll).unwrap().is_dll);
        assert_eq!(info.sections[1].name, ".pdata");
    }

    #[test]
    fn what_is_not_a_64_bit_image_does_not_read() {
        let good = headers(0x5000, &[(".text", 0x1000, 0x10, SCN_MEM_EXECUTE)]);
        assert!(ImageInfo::parse(&good[..0x40]).is_none(), "cut short");
        let mut b = good.clone();
        b[0] = b'X';
        assert!(ImageInfo::parse(&b).is_none());
        let mut b = good.clone();
        b[0x80] = b'X';
        assert!(ImageInfo::parse(&b).is_none());
        let mut b = good;
        b[0x98..0x9A].copy_from_slice(&0x10Bu16.to_le_bytes());
        assert!(ImageInfo::parse(&b).is_none(), "32-bit");
    }
}
