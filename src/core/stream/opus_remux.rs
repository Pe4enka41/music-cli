use ogg::writing::{PacketWriteEndInfo, PacketWriter};
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;
use symphonia::core::codecs::audio::well_known::CODEC_ID_OPUS;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

// yt-dlp can return Opus in WebM. Repackage the packets into Ogg so Lofty can
// write Vorbis comments and artwork. The audio itself is never re-encoded.
pub(super) fn webm_to_ogg(src: &Path, dst: &Path, cancelled: &impl Fn() -> bool) -> io::Result<()> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Некорректный WebM Opus");
    let source = MediaSourceStream::new(Box::new(File::open(src)?), Default::default());
    let mut format = symphonia::default::get_probe()
        .probe(
            &Hint::new(),
            source,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(io::Error::other)?;
    let track = format.default_track(TrackType::Audio).ok_or_else(invalid)?;
    let params = track
        .codec_params
        .as_ref()
        .and_then(|params| params.audio())
        .filter(|params| params.codec == CODEC_ID_OPUS)
        .ok_or_else(invalid)?;
    let head = params
        .extra_data
        .as_deref()
        .filter(|bytes| bytes.starts_with(b"OpusHead") && bytes.len() >= 19)
        .ok_or_else(invalid)?
        .to_vec();
    let track_id = track.id;
    let serial = rand::random();
    let mut writer = PacketWriter::new(BufWriter::new(File::create_new(dst)?));
    writer.write_packet(head, serial, PacketWriteEndInfo::EndPage, 0)?;
    writer.write_packet(
        &b"OpusTags\x09\0\0\0music-cli\0\0\0\0"[..],
        serial,
        PacketWriteEndInfo::EndPage,
        0,
    )?;

    let mut samples = 0;
    let mut previous = None;
    while let Some(packet) = format.next_packet().map_err(io::Error::other)? {
        if cancelled() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        if packet.track_id != track_id {
            continue;
        }
        if let Some(bytes) = previous.take() {
            writer.write_packet(bytes, serial, PacketWriteEndInfo::NormalPacket, samples)?;
        }
        samples += opus_samples(&packet.data).ok_or_else(invalid)?;
        previous = Some(packet.data.into_vec());
    }
    writer.write_packet(
        previous.ok_or_else(invalid)?,
        serial,
        PacketWriteEndInfo::EndStream,
        samples,
    )?;
    writer.into_inner().flush()
}

fn opus_samples(packet: &[u8]) -> Option<u64> {
    // RFC 6716 section 3: TOC configuration and frame count, at 48 kHz.
    let toc = *packet.first()?;
    let config = (toc >> 3) as usize;
    let frame_samples = match config {
        0..=11 => [480, 960, 1920, 2880][config % 4],
        12..=15 => [480, 960][config % 2],
        _ => [120, 240, 480, 960][config % 4],
    };
    let frames = match toc & 3 {
        0 => 1,
        1 | 2 => 2,
        _ => u64::from(packet.get(1)? & 0x3f),
    };
    let samples = frames * frame_samples;
    (1..=5760).contains(&samples).then_some(samples)
}
