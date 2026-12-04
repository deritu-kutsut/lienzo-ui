//! Layered PSD files (8-bit RGB), the format Photopea, PhotoCraft and most image editors share: a writer for the
//! design's layers and groups, and a reader that turns a PSD into a design (each layer becomes a picture element).

use std::io::Read;

/// One pixel layer.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub name: String,
    pub left: i32,
    pub top: i32,
    pub width: u32,
    pub height: u32,
    /// `width * height * 4` bytes, straight alpha.
    pub rgba: Vec<u8>,
    pub visible: bool,
    pub opacity: u8,
}

/// A layer or a group, listed bottom to top.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Layer(Layer),
    Group { name: String, visible: bool, opacity: u8, items: Vec<Item> },
}

/// Largest side of a canvas, and the most pixel bytes of all layers read from one file.
const MAX_SIDE: u32 = 16_384;
const MAX_BYTES: u64 = 160 * 1024 * 1024;
const MAX_LAYERS: usize = 2000;

// =====================================================================================================================
// Writing
// =====================================================================================================================

fn be16(o: &mut Vec<u8>, v: u16) {
    o.extend_from_slice(&v.to_be_bytes());
}

fn be32(o: &mut Vec<u8>, v: u32) {
    o.extend_from_slice(&v.to_be_bytes());
}

/// PackBits of one row.
fn pack_row(row: &[u8], out: &mut Vec<u8>) {
    let mut i = 0;
    while i < row.len() {
        let mut run = 1;
        while i + run < row.len() && run < 128 && row[i + run] == row[i] {
            run += 1;
        }
        if run >= 3 {
            out.push((1i32 - run as i32) as u8);
            out.push(row[i]);
            i += run;
        } else {
            let start = i;
            while i < row.len() && i - start < 128 && !(i + 2 < row.len() && row[i] == row[i + 1] && row[i] == row[i + 2]) {
                i += 1;
            }
            out.push((i - start - 1) as u8);
            out.extend_from_slice(&row[start..i]);
        }
    }
}

/// The rows of channel `c` of an RGBA picture: (row lengths, packed bytes).
fn pack_channel(rgba: &[u8], w: u32, h: u32, c: usize) -> (Vec<u16>, Vec<u8>) {
    let mut lengths = Vec::with_capacity(h as usize);
    let mut data = Vec::new();
    let mut row = vec![0u8; w as usize];
    for y in 0..h as usize {
        for (x, v) in row.iter_mut().enumerate() {
            *v = rgba[(y * w as usize + x) * 4 + c];
        }
        let before = data.len();
        pack_row(&row, &mut data);
        lengths.push((data.len() - before) as u16);
    }
    (lengths, data)
}

struct Record {
    name: String,
    rect: [i32; 4],
    channels: Vec<(i16, Vec<u8>)>,
    visible: bool,
    opacity: u8,
    /// `lsct` section divider: 1 open group, 3 the hidden end of a group.
    section: Option<u32>,
}

fn records(items: &[Item], out: &mut Vec<Record>) {
    let empty = || [-1i16, 0, 1, 2].iter().map(|id| (*id, vec![0, 0])).collect::<Vec<_>>();
    for item in items {
        match item {
            Item::Layer(l) => {
                let channels = [(-1i16, 3usize), (0, 0), (1, 1), (2, 2)]
                    .iter()
                    .map(|(id, c)| {
                        let (lengths, data) = pack_channel(&l.rgba, l.width, l.height, *c);
                        let mut b = vec![0u8, 1];
                        lengths.iter().for_each(|n| be16(&mut b, *n));
                        b.extend(data);
                        (*id, b)
                    })
                    .collect();
                out.push(Record { name: l.name.clone(), rect: [l.top, l.left, l.top + l.height as i32, l.left + l.width as i32], channels, visible: l.visible, opacity: l.opacity, section: None });
            }
            Item::Group { name, visible, opacity, items } => {
                out.push(Record { name: "</Layer group>".into(), rect: [0; 4], channels: empty(), visible: true, opacity: 255, section: Some(3) });
                records(items, out);
                out.push(Record { name: name.clone(), rect: [0; 4], channels: empty(), visible: *visible, opacity: *opacity, section: Some(1) });
            }
        }
    }
}

/// The bytes of a PSD of `w` × `h` pixels with those layers; `composite` is the flattened picture (RGBA).
pub fn write(w: u32, h: u32, items: &[Item], composite: &[u8]) -> Result<Vec<u8>, String> {
    if w == 0 || h == 0 || w > 30_000 || h > 30_000 || composite.len() != (w * h * 4) as usize {
        return Err("the picture cannot be saved as a PSD".into());
    }
    let mut list = Vec::new();
    records(items, &mut list);
    if list.len() > i16::MAX as usize {
        return Err("too many layers for a PSD".into());
    }
    let mut info = Vec::new();
    // a negative count: the first alpha channel of the flattened picture is its transparency
    be16(&mut info, (-(list.len() as i16)) as u16);
    for r in &list {
        r.rect.iter().for_each(|v| be32(&mut info, *v as u32));
        be16(&mut info, r.channels.len() as u16);
        for (id, data) in &r.channels {
            be16(&mut info, *id as u16);
            be32(&mut info, data.len() as u32);
        }
        info.extend_from_slice(b"8BIMnorm");
        let flags = if r.visible { 8 } else { 8 | 2 };
        info.extend_from_slice(&[r.opacity, 0, flags, 0]);
        let mut extra = Vec::new();
        be32(&mut extra, 0);
        be32(&mut extra, 0);
        let ascii: Vec<u8> = r.name.chars().take(60).map(|c| if c.is_ascii() && !c.is_ascii_control() { c as u8 } else { b'_' }).collect();
        extra.push(ascii.len() as u8);
        extra.extend(&ascii);
        while (extra.len() - 8) % 4 != 0 {
            extra.push(0);
        }
        let utf16: Vec<u16> = r.name.chars().take(200).collect::<String>().encode_utf16().collect();
        extra.extend_from_slice(b"8BIMluni");
        be32(&mut extra, (4 + utf16.len() * 2 + utf16.len() % 2 * 2) as u32);
        be32(&mut extra, utf16.len() as u32);
        utf16.iter().for_each(|u| be16(&mut extra, *u));
        if utf16.len() % 2 == 1 {
            be16(&mut extra, 0);
        }
        if let Some(kind) = r.section {
            extra.extend_from_slice(b"8BIMlsct");
            be32(&mut extra, 4);
            be32(&mut extra, kind);
        }
        be32(&mut info, extra.len() as u32);
        info.extend(extra);
    }
    for r in &list {
        r.channels.iter().for_each(|(_, d)| info.extend_from_slice(d));
    }
    if info.len() % 2 == 1 {
        info.push(0);
    }
    let mut o = b"8BPS".to_vec();
    be16(&mut o, 1);
    o.extend_from_slice(&[0; 6]);
    be16(&mut o, 4);
    be32(&mut o, h);
    be32(&mut o, w);
    be16(&mut o, 8);
    be16(&mut o, 3);
    be32(&mut o, 0); // color mode data
    be32(&mut o, 0); // image resources
    be32(&mut o, info.len() as u32 + 8);
    be32(&mut o, info.len() as u32);
    o.extend(info);
    be32(&mut o, 0); // global layer mask
    be16(&mut o, 1); // RLE
    let packed: Vec<(Vec<u16>, Vec<u8>)> = (0..4).map(|c| pack_channel(composite, w, h, c)).collect();
    packed.iter().for_each(|(lengths, _)| lengths.iter().for_each(|n| be16(&mut o, *n)));
    packed.iter().for_each(|(_, data)| o.extend_from_slice(data));
    Ok(o)
}

// =====================================================================================================================
// Reading
// =====================================================================================================================

struct In<'a> {
    d: &'a [u8],
    at: usize,
}

impl<'a> In<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.at.checked_add(n).filter(|e| *e <= self.d.len()).ok_or("the PSD is cut short or damaged")?;
        let s = &self.d[self.at..end];
        self.at = end;
        Ok(s)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_be_bytes(self.take(2)?.try_into().unwrap_or_default()))
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into().unwrap_or_default()))
    }
    fn block(&mut self) -> Result<In<'a>, String> {
        let n = self.u32()? as usize;
        Ok(In { d: self.take(n)?, at: 0 })
    }
}

/// False when the row ends before `want` bytes.
fn unpack_bits(src: &[u8], out: &mut Vec<u8>, want: usize) -> bool {
    let end = out.len() + want;
    let mut i = 0;
    while i < src.len() && out.len() < end {
        let n = src[i] as i8;
        i += 1;
        if n >= 0 {
            let count = (n as usize + 1).min(src.len() - i).min(end - out.len());
            out.extend_from_slice(&src[i..i + count]);
            i += n as usize + 1;
        } else if n != -128 && i < src.len() {
            let count = (1 - n as isize) as usize;
            out.resize((out.len() + count).min(end), src[i]);
            i += 1;
        }
    }
    out.len() == end
}

/// The 8-bit plane of one channel.
fn channel(data: &[u8], w: usize, h: usize) -> Result<Vec<u8>, String> {
    let mut r = In { d: data, at: 0 };
    let size = w * h;
    if size == 0 {
        return Ok(Vec::new());
    }
    let compression = r.u16()?;
    let rest = &data[r.at..];
    match compression {
        0 => Ok(r.take(size)?.to_vec()),
        1 => {
            let lengths: Vec<usize> = (0..h).map(|_| r.u16().map(|v| v as usize)).collect::<Result<_, _>>()?;
            let mut out = Vec::with_capacity(size);
            for n in lengths {
                if !unpack_bits(r.take(n)?, &mut out, w) {
                    return Err("a layer of the PSD is cut short".into());
                }
            }
            Ok(out)
        }
        2 | 3 => {
            let mut out = Vec::with_capacity(size);
            flate2::read::ZlibDecoder::new(rest).take(size as u64).read_to_end(&mut out).map_err(|_| "a layer of the PSD cannot be decompressed")?;
            if out.len() != size {
                return Err("a layer of the PSD is cut short".into());
            }
            if compression == 3 {
                for row in out.chunks_mut(w) {
                    for x in 1..row.len() {
                        row[x] = row[x].wrapping_add(row[x - 1]);
                    }
                }
            }
            Ok(out)
        }
        _ => Err("a layer of the PSD uses an unknown compression".into()),
    }
}

struct Head {
    name: String,
    rect: [i32; 4],
    channels: Vec<(i16, usize)>,
    visible: bool,
    opacity: u8,
    section: u32,
}

fn head(r: &mut In) -> Result<Head, String> {
    let rect = [r.u32()? as i32, r.u32()? as i32, r.u32()? as i32, r.u32()? as i32];
    let n = r.u16()?;
    if n > 60 {
        return Err("the PSD is damaged (too many channels)".into());
    }
    let channels = (0..n).map(|_| Ok::<_, String>((r.u16()? as i16, r.u32()? as usize))).collect::<Result<Vec<_>, _>>()?;
    r.take(8)?; // signature and blend mode
    let opacity = r.u8()?;
    r.u8()?;
    let flags = r.u8()?;
    r.u8()?;
    let mut extra = r.block()?;
    extra.block()?; // mask
    extra.block()?; // blending ranges
    let len = extra.u8()? as usize;
    let mut name = String::from_utf8_lossy(extra.take(len)?).into_owned();
    extra.take((4 - (len + 1) % 4) % 4)?;
    let mut section = 0;
    while extra.at + 12 <= extra.d.len() {
        extra.take(4)?;
        let key = extra.take(4)?;
        let mut body = extra.block()?;
        match key {
            b"luni" => {
                let n = (body.u32()? as usize).min(1000);
                let units = (0..n).map(|_| body.u16()).collect::<Result<Vec<_>, _>>()?;
                name = String::from_utf16_lossy(&units).trim_end_matches('\0').to_string();
            }
            b"lsct" | b"lsdk" => section = body.u32()?,
            _ => {}
        }
        // some writers pad the blocks to an even length
        if extra.at % 2 == 1 && extra.d.get(extra.at) == Some(&0) {
            extra.at += 1;
        }
    }
    Ok(Head { name, rect, channels, visible: flags & 2 == 0, opacity, section })
}

/// Reads a PSD: canvas size and its layers, bottom to top. 8-bit RGB and grayscale only.
pub fn read(data: &[u8]) -> Result<(u32, u32, Vec<Item>), String> {
    let mut r = In { d: data, at: 0 };
    if r.take(4)? != b"8BPS" {
        return Err("that is not a PSD file".into());
    }
    if r.u16()? != 1 {
        return Err("large documents (.psb) are not supported: save it as .psd".into());
    }
    r.take(6)?;
    r.u16()?;
    let (h, w, depth, mode) = (r.u32()?, r.u32()?, r.u16()?, r.u16()?);
    if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE {
        return Err("the canvas of the PSD is too large".into());
    }
    if depth != 8 || (mode != 3 && mode != 1) {
        return Err("only 8-bit RGB or grayscale PSD files are supported: convert it first".into());
    }
    r.block()?;
    r.block()?;
    let mut section = r.block()?;
    let mut info = section.block()?;
    if info.d.is_empty() {
        return Err("the PSD has no layers: save it keeping the layers".into());
    }
    let count = (info.u16()? as i16).unsigned_abs() as usize;
    if count > MAX_LAYERS {
        return Err("the PSD has too many layers".into());
    }
    let heads: Vec<Head> = (0..count).map(|_| head(&mut info)).collect::<Result<_, _>>()?;
    let mut total = 0u64;
    let mut stack: Vec<Vec<Item>> = vec![Vec::new()];
    for l in heads {
        let [top, left, bottom, right] = l.rect;
        let (lw, lh) = ((right as i64 - left as i64).max(0) as u64, (bottom as i64 - top as i64).max(0) as u64);
        if lw > MAX_SIDE as u64 || lh > MAX_SIDE as u64 {
            return Err("a layer of the PSD is too large".into());
        }
        total += lw * lh * 4;
        if total > MAX_BYTES {
            return Err("the layers of the PSD need too much memory".into());
        }
        let (lw, lh) = (lw as usize, lh as usize);
        let mut planes: [Option<Vec<u8>>; 4] = [None, None, None, None];
        for (id, len) in &l.channels {
            let bytes = info.take(*len)?;
            let slot = match id {
                0..=2 => *id as usize,
                -1 => 3,
                _ => continue, // masks
            };
            if l.section == 0 {
                planes[slot] = Some(channel(bytes, lw, lh)?);
            }
        }
        match l.section {
            // the end marker of a group comes first (bottom)
            3 => stack.push(Vec::new()),
            1 | 2 => {
                let items = if stack.len() > 1 { stack.pop().unwrap_or_default() } else { Vec::new() };
                if let Some(parent) = stack.last_mut() {
                    parent.push(Item::Group { name: l.name, visible: l.visible, opacity: l.opacity, items });
                }
            }
            _ => {
                if lw == 0 || lh == 0 {
                    continue;
                }
                let mut rgba = vec![255u8; lw * lh * 4];
                for (c, plane) in planes.iter().enumerate() {
                    let gray = if mode == 1 && (c == 1 || c == 2) { planes[0].as_ref() } else { plane.as_ref() };
                    if let Some(p) = gray {
                        for (i, v) in p.iter().enumerate().take(lw * lh) {
                            rgba[i * 4 + c] = *v;
                        }
                    }
                }
                if let Some(top_list) = stack.last_mut() {
                    top_list.push(Item::Layer(Layer { name: l.name, left, top, width: lw as u32, height: lh as u32, rgba, visible: l.visible, opacity: l.opacity }));
                }
            }
        }
    }
    // unbalanced groups: keep their layers
    while stack.len() > 1 {
        let items = stack.pop().unwrap_or_default();
        if let Some(parent) = stack.last_mut() {
            parent.extend(items);
        }
    }
    Ok((w, h, stack.pop().unwrap_or_default()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer(name: &str, w: u32, h: u32, visible: bool) -> Layer {
        let rgba = (0..w * h * 4).map(|i| if i % 7 < 4 { 200 } else { (i % 251) as u8 }).collect();
        Layer { name: name.into(), left: -3, top: 5, width: w, height: h, rgba, visible, opacity: 128 }
    }

    #[test]
    fn layers_and_groups_survive_a_round_trip() {
        let items = vec![
            Item::Layer(layer("Fondo ñ 背景", 300, 3, true)),
            Item::Group { name: "Menu".into(), visible: false, opacity: 255, items: vec![Item::Layer(layer("a", 1, 1, false)), Item::Group { name: "Inner".into(), visible: true, opacity: 200, items: vec![Item::Layer(layer("b", 5, 4, true))] }] },
        ];
        let bytes = write(64, 32, &items, &vec![10; 64 * 32 * 4]).unwrap();
        let (w, h, back) = read(&bytes).unwrap();
        assert_eq!((w, h), (64, 32));
        assert_eq!(back, items);
    }

    #[test]
    fn damaged_files_are_errors_not_panics() {
        let good = write(8, 8, &[Item::Layer(layer("a", 8, 8, true))], &vec![0; 256]).unwrap();
        for cut in 0..good.len() {
            let _ = read(&good[..cut]);
        }
        for at in 0..good.len() {
            let mut bad = good.clone();
            bad[at] = 0xff;
            let _ = read(&bad);
        }
        assert!(read(b"nope").is_err());
    }
}
