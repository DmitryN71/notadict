//! Recordings that phones and browsers cannot play as they are.

use crate::{bad, io::ReadAt, Result};
use lewton::{
    audio::{read_audio_packet_generic, PreviousWindowRight},
    header::{read_header_comment, read_header_ident, read_header_setup},
};
use ogg::PacketReader;
use oxideav_speex::{SpeexHeader, SpeexStreamDecoder};
use std::io::{Error as IoError, Read, Seek, SeekFrom};

/// An uncompressed `.wav`.
fn wav(samples: &[i16], rate: u32, channels: u16) -> Vec<u8> {
    let size = samples.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0");
    out.extend(channels.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * channels as u32 * 2).to_le_bytes());
    out.extend((channels * 2).to_le_bytes());
    out.extend(b"\x10\0data");
    out.extend(size.to_le_bytes());
    samples.iter().for_each(|s| out.extend(s.to_le_bytes()));
    out
}

/// Turns Ogg/Speex into `.wav`; None when the file is something else.
pub fn speex_to_wav(data: &[u8]) -> Option<Vec<u8>> {
    if !data.starts_with(b"OggS") || !data.get(..128)?.windows(8).any(|w| w == b"Speex   ") {
        return None;
    }
    let mut packets = PacketReader::new(std::io::Cursor::new(data));
    let head = SpeexHeader::parse(&packets.read_packet().ok()??.data).ok()?;
    let mut decoder = SpeexStreamDecoder::for_header(&head).ok()?;
    decoder.set_enhancer(true);
    for _ in 0..1 + head.extra_headers.min(16) {
        packets.read_packet().ok()?;
    }
    let mut samples = Vec::new();
    // A damaged end is no reason to be silent.
    while let Ok(Some(p)) = packets.read_packet() {
        let part = match head.nb_channels {
            2 => decoder.decode_packet_stereo_i16(&p.data),
            _ => decoder.decode_packet_pcm_i16(&p.data),
        };
        samples.extend(part.unwrap_or_default());
    }
    Some(wav(&samples, decoder.output_rate_hz(), if head.nb_channels == 2 { 2 } else { 1 }))
}

/// The rest of a file as a stream.
struct Tail<'a> {
    src: &'a dyn ReadAt,
    start: u64,
    pos: u64,
}
impl Read for Tail<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let left = self.src.len().saturating_sub(self.start + self.pos);
        let n = left.min(buf.len() as u64) as usize;
        self.src.read_at(self.start + self.pos, &mut buf[..n])?;
        self.pos += n as u64;
        Ok(n)
    }
}
impl Seek for Tail<'_> {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        let pos = match to {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::Current(n) => self.pos.checked_add_signed(n),
            SeekFrom::End(n) => (self.src.len() - self.start).checked_add_signed(n),
        };
        self.pos = pos.ok_or_else(|| IoError::from(std::io::ErrorKind::InvalidInput))?;
        Ok(self.pos)
    }
}

/// Cuts `count` samples out of the Ogg/Vorbis stream at `start` of a file.
pub fn vorbis_cut(src: &dyn ReadAt, start: u64, from: u64, count: u64) -> Result<Vec<u8>> {
    let mut packets = PacketReader::new(Tail { src, start, pos: 0 });
    let mut header = || match packets.read_packet() {
        Ok(Some(p)) => Ok(p.data),
        _ => bad("the sound has no header"),
    };
    let Ok(ident) = read_header_ident(&header()?) else { return bad("the sound is not Vorbis") };
    let comment = header()?;
    let sizes = (ident.blocksize_0, ident.blocksize_1);
    let (Ok(_), Ok(setup)) = (read_header_comment(&comment), read_header_setup(&header()?, ident.audio_channels, sizes)) else {
        return bad("the sound has a damaged header");
    };

    // Begin a little earlier: a packet needs the one before it, and the position
    // is only known at the end of a page.
    let near = from.saturating_sub(ident.audio_sample_rate as u64 * 2);
    let mut pos = Some(0);
    if near > 0 {
        match packets.seek_absgp(None, near) {
            Ok(true) => pos = None,
            _ => return bad("the sound is cut"),
        }
    }
    let channels = ident.audio_channels as u64;
    let mut state = PreviousWindowRight::new();
    let mut samples: Vec<i16> = Vec::new();
    while let Ok(Some(p)) = packets.read_packet() {
        let part: std::result::Result<lewton::samples::InterleavedSamples<i16>, _> =
            read_audio_packet_generic(&ident, &setup, &p.data, &mut state);
        if let Ok(part) = part {
            samples.extend(part.samples);
        }
        let have = samples.len() as u64 / channels;
        if pos.is_none() && p.last_in_page() {
            pos = p.absgp_page().checked_sub(have);
        }
        if pos.is_some_and(|pos| pos + have >= from + count) {
            break;
        }
    }
    let Some(skip) = pos.and_then(|pos| from.checked_sub(pos)) else { return bad("the sound is cut") };
    let part = samples.get((skip * channels) as usize..).unwrap_or(&[]);
    let part = &part[..part.len().min((count * channels) as usize)];
    if part.is_empty() {
        return bad("the sound is cut");
    }
    Ok(wav(part, ident.audio_sample_rate, channels as u16))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speex() {
        let data = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/sound/tone.spx")).unwrap();
        let wav = speex_to_wav(&data).unwrap();
        assert_eq!(wav[..4], *b"RIFF");
        assert_eq!(wav[24..28], 16000u32.to_le_bytes());
        // Half a second, rounded up to whole frames.
        assert!((16000..18000).contains(&wav.len()), "{}", wav.len());
        assert!(speex_to_wav(b"RIFF....").is_none());
    }
}
