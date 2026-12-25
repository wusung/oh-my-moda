//! 攔截程式的內容：`ommd` 執行檔的開頭部分。
//!
//! ELF 執行檔最後的符號表與除錯資訊在執行時用不到，略去後 release 約少四分之一，debug 約少八成五。
//! 看不懂的格式（例如 macOS）整份複製。

use std::fs::File;
use std::io::{self, Write};
use std::os::unix::fs::FileExt;

const HEADER: usize = 64;
const CHUNK: usize = 1 << 20;

pub struct Image<'a> {
    source: &'a File,
    len: u64,
    /// 檔案開頭；略去區段表時，指向它的欄位清為 0。
    header: Vec<u8>,
}

impl<'a> Image<'a> {
    pub fn new(source: &'a File) -> io::Result<Self> {
        let size = source.metadata()?.len();
        let mut header = vec![0; HEADER.min(size as usize)];
        source.read_exact_at(&mut header, 0)?;
        let loaded = loaded_len(source, &header)?.filter(|len| (HEADER as u64..size).contains(len));
        if loaded.is_some() {
            // e_shoff、e_shnum、e_shstrndx
            [40..48, 60..64].into_iter().for_each(|field| header[field].fill(0));
        }
        Ok(Self { source, len: loaded.unwrap_or(size), header })
    }

    /// 依序處理每一段內容；`each` 回 `false` 時停止。
    fn for_each(&self, mut each: impl FnMut(&[u8], u64) -> io::Result<bool>) -> io::Result<bool> {
        let mut buffer = vec![0; CHUNK];
        let mut offset = 0;
        while offset < self.len {
            let chunk = &mut buffer[..CHUNK.min((self.len - offset) as usize)];
            self.source.read_exact_at(chunk, offset)?;
            if offset == 0 {
                chunk[..self.header.len()].copy_from_slice(&self.header);
            }
            if !each(chunk, offset)? {
                return Ok(false);
            }
            offset += chunk.len() as u64;
        }
        Ok(true)
    }

    pub fn write_to(&self, file: &mut File) -> io::Result<()> {
        self.for_each(|chunk, _| file.write_all(chunk).map(|()| true)).map(drop)
    }

    /// `file` 的內容與這份相同。
    pub fn matches(&self, file: &File) -> io::Result<bool> {
        if file.metadata()?.len() != self.len {
            return Ok(false);
        }
        let mut buffer = vec![0; CHUNK];
        self.for_each(|chunk, offset| {
            let found = &mut buffer[..chunk.len()];
            file.read_exact_at(found, offset)?;
            Ok(found == chunk)
        })
    }
}

/// 執行時會載入的部分到哪裡為止；不是 64 位元 little-endian 的 ELF 時回 `None`。
fn loaded_len(source: &File, header: &[u8]) -> io::Result<Option<u64>> {
    if header.len() < HEADER || !header.starts_with(b"\x7fELF\x02\x01") {
        return Ok(None);
    }
    let u16_at = |bytes: &[u8], at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let u64_at = |bytes: &[u8], at: usize| u64::from_le_bytes(std::array::from_fn(|i| bytes[at + i]));
    let (offset, size, count) = (u64_at(header, 32), u16_at(header, 54) as usize, u16_at(header, 56) as usize);
    if size != 56 || count == 0 || count == 0xffff {
        return Ok(None);
    }
    let mut table = vec![0; size * count];
    source.read_exact_at(&mut table, offset)?;
    let segments = table.chunks(size).map(|entry| u64_at(entry, 8).checked_add(u64_at(entry, 32)));
    let end = segments.chain([offset.checked_add(table.len() as u64)]).try_fold(0, |end, segment| segment.map(|s| s.max(end)));
    Ok(end)
}
