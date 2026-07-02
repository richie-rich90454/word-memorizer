//! Silent WAV file generation (PLAN.md §10.1).
//!
//! [`generate_silent_wav`] produces a valid RIFF/WAVE file containing PCM
//! 16-bit mono silence of the requested duration. The Piper daemon uses
//! this as the fallback payload of [`StubEngine`](super::engine::StubEngine)
//! when `piper-rs` is not compiled in, so callers can exercise the full
//! IPC + caching pipeline without a real synthesiser.
//!
//! Header layout (44 bytes):
//! ```text
//! offset  size  field
//!   0       4    "RIFF"
//!   4       4    file_size - 8 (u32 LE)
//!   8       4    "WAVE"
//!  12       4    "fmt "
//!  16       4    fmt chunk size = 16 (u32 LE)
//!  20       2    audio format = 1 (PCM, u16 LE)
//!  22       2    channels = 1 (mono, u16 LE)
//!  24       4    sample rate (u32 LE)
//!  28       4    byte rate = sample_rate * 2 (u32 LE)
//!  32       2    block align = 2 (u16 LE)
//!  34       2    bits per sample = 16 (u16 LE)
//!  36       4    "data"
//!  40       4    data size = num_samples * 2 (u32 LE)
//!  44       N    PCM samples (all zeros for silence)
//! ```
use std::io::Cursor;
use std::io::Read;
/// Bytes per sample for 16-bit PCM.
const BYTES_PER_SAMPLE: u32=2;
/// Number of channels (mono).
const CHANNELS: u16=1;
/// PCM audio format code.
const PCM_FORMAT: u16=1;
/// Size of the `fmt ` chunk body.
const FMT_CHUNK_SIZE: u32=16;
/// Total size of the WAV header (RIFF + fmt + data chunk headers).
pub const WAV_HEADER_SIZE: u32=44;
/// Metadata parsed back from a WAV header (used by tests and `StubEngine`).
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WavHeader{
    pub sample_rate: u32,
    pub channels: u16,
    pub bits_per_sample: u16,
    pub data_size: u32,
}
/// Generate a silent 16-bit PCM mono WAV file of `duration_ms` at `sample_rate`.
///
/// The returned `Vec<u8>` contains the full 44-byte header followed by zero
/// PCM samples. `duration_ms=0` produces a header with an empty data chunk.
/// `sample_rate=0` is treated as a single silent sample (avoids division by
/// zero) and is otherwise meaningless.
pub fn generate_silent_wav(duration_ms: u32, sample_rate: u32) -> Vec<u8>{
    let num_samples=num_samples(duration_ms, sample_rate);
    let data_size=num_samples.saturating_mul(BYTES_PER_SAMPLE);
    let mut wav=Vec::with_capacity(WAV_HEADER_SIZE as usize+data_size as usize);
    // RIFF header
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(WAV_HEADER_SIZE-8+data_size).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    // fmt chunk
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&FMT_CHUNK_SIZE.to_le_bytes());
    wav.extend_from_slice(&PCM_FORMAT.to_le_bytes());
    wav.extend_from_slice(&CHANNELS.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    let byte_rate=sample_rate.saturating_mul(BYTES_PER_SAMPLE);
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    let block_align=CHANNELS.saturating_mul(BYTES_PER_SAMPLE as u16);
    wav.extend_from_slice(&block_align.to_le_bytes());
    let bits_per_sample: u16=(BYTES_PER_SAMPLE as u16)*8;
    wav.extend_from_slice(&bits_per_sample.to_le_bytes());
    // data chunk
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_size.to_le_bytes());
    // PCM samples (all zeros for silence)
    wav.resize(WAV_HEADER_SIZE as usize+data_size as usize, 0);
    wav
}
/// Compute the number of samples for `duration_ms` at `sample_rate`.
///
/// `sample_rate=0` yields a single sample so the WAV header is still valid.
fn num_samples(duration_ms: u32, sample_rate: u32) -> u32{
    if sample_rate==0{
        return 1;
    }
    ((duration_ms as u64).saturating_mul(sample_rate as u64)/1000) as u32
}
/// Parse a WAV header from the first 44 bytes of `bytes`.
///
/// Returns `None` if the bytes do not start with a valid RIFF/WAVE/fmt /
/// data layout. Useful for round-trip verification in tests and for the
/// stub engine to read back the duration of a synthesised file.
#[allow(dead_code)]
pub fn parse_wav_header(bytes: &[u8]) -> Option<WavHeader>{
    if bytes.len()<WAV_HEADER_SIZE as usize{
        return None;
    }
    let mut cursor=Cursor::new(bytes);
    let mut riff=[0u8; 4];
    cursor.read_exact(&mut riff).ok()?;
    if &riff!=b"RIFF"{
        return None;
    }
    let mut _file_size=[0u8; 4];
    cursor.read_exact(&mut _file_size).ok()?;
    let mut wave=[0u8; 4];
    cursor.read_exact(&mut wave).ok()?;
    if &wave!=b"WAVE"{
        return None;
    }
    let mut fmt_tag=[0u8; 4];
    cursor.read_exact(&mut fmt_tag).ok()?;
    if &fmt_tag!=b"fmt "{
        return None;
    }
    let mut fmt_size=[0u8; 4];
    cursor.read_exact(&mut fmt_size).ok()?;
    let mut audio_format=[0u8; 2];
    cursor.read_exact(&mut audio_format).ok()?;
    if u16::from_le_bytes(audio_format)!=PCM_FORMAT{
        return None;
    }
    let mut channels=[0u8; 2];
    cursor.read_exact(&mut channels).ok()?;
    let channels=u16::from_le_bytes(channels);
    let mut sample_rate=[0u8; 4];
    cursor.read_exact(&mut sample_rate).ok()?;
    let sample_rate=u32::from_le_bytes(sample_rate);
    let mut _byte_rate=[0u8; 4];
    cursor.read_exact(&mut _byte_rate).ok()?;
    let mut _block_align=[0u8; 2];
    cursor.read_exact(&mut _block_align).ok()?;
    let mut bits_per_sample=[0u8; 2];
    cursor.read_exact(&mut bits_per_sample).ok()?;
    let bits_per_sample=u16::from_le_bytes(bits_per_sample);
    let mut data_tag=[0u8; 4];
    cursor.read_exact(&mut data_tag).ok()?;
    if &data_tag!=b"data"{
        return None;
    }
    let mut data_size=[0u8; 4];
    cursor.read_exact(&mut data_size).ok()?;
    let data_size=u32::from_le_bytes(data_size);
    Some(WavHeader{
        sample_rate,
        channels,
        bits_per_sample,
        data_size,
    })
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn header_has_correct_size(){
        let wav=generate_silent_wav(0, 22050);
        assert_eq!(wav.len(), WAV_HEADER_SIZE as usize);
    }
    #[test]
    fn header_starts_with_riff_magic(){
        let wav=generate_silent_wav(100, 22050);
        assert_eq!(&wav[0..4], b"RIFF");
    }
    #[test]
    fn header_contains_wave_magic(){
        let wav=generate_silent_wav(100, 22050);
        assert_eq!(&wav[8..12], b"WAVE");
    }
    #[test]
    fn header_contains_fmt_chunk(){
        let wav=generate_silent_wav(100, 22050);
        assert_eq!(&wav[12..16], b"fmt ");
        let fmt_size=u32::from_le_bytes([wav[16], wav[17], wav[18], wav[19]]);
        assert_eq!(fmt_size, 16);
    }
    #[test]
    fn header_uses_pcm_format(){
        let wav=generate_silent_wav(100, 22050);
        let format=u16::from_le_bytes([wav[20], wav[21]]);
        assert_eq!(format, PCM_FORMAT);
    }
    #[test]
    fn header_uses_mono_channels(){
        let wav=generate_silent_wav(100, 22050);
        let channels=u16::from_le_bytes([wav[22], wav[23]]);
        assert_eq!(channels, 1);
    }
    #[test]
    fn header_records_sample_rate(){
        let wav=generate_silent_wav(100, 22050);
        let sample_rate=u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]);
        assert_eq!(sample_rate, 22050);
    }
    #[test]
    fn header_records_byte_rate(){
        let wav=generate_silent_wav(100, 22050);
        let byte_rate=u32::from_le_bytes([wav[28], wav[29], wav[30], wav[31]]);
        assert_eq!(byte_rate, 22050*2);
    }
    #[test]
    fn header_records_block_align(){
        let wav=generate_silent_wav(100, 22050);
        let block_align=u16::from_le_bytes([wav[32], wav[33]]);
        assert_eq!(block_align, 2);
    }
    #[test]
    fn header_records_16_bits_per_sample(){
        let wav=generate_silent_wav(100, 22050);
        let bits=u16::from_le_bytes([wav[34], wav[35]]);
        assert_eq!(bits, 16);
    }
    #[test]
    fn header_contains_data_tag(){
        let wav=generate_silent_wav(100, 22050);
        assert_eq!(&wav[36..40], b"data");
    }
    #[test]
    fn data_size_matches_duration(){
        let wav=generate_silent_wav(1000, 22050);
        let data_size=u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]);
        // 1000 ms = 1 second = 22050 samples * 2 bytes = 44100 bytes.
        assert_eq!(data_size, 44100);
        assert_eq!(wav.len(), WAV_HEADER_SIZE as usize+44100);
    }
    #[test]
    fn samples_are_all_zero_for_silence(){
        let wav=generate_silent_wav(500, 22050);
        for &byte in &wav[WAV_HEADER_SIZE as usize..]{
            assert_eq!(byte, 0);
        }
    }
    #[test]
    fn zero_duration_produces_header_only(){
        let wav=generate_silent_wav(0, 22050);
        assert_eq!(wav.len(), WAV_HEADER_SIZE as usize);
        let data_size=u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]);
        assert_eq!(data_size, 0);
    }
    #[test]
    fn different_sample_rates_produce_different_byte_rates(){
        let wav_22k=generate_silent_wav(1000, 22050);
        let wav_44k=generate_silent_wav(1000, 44100);
        let br_22k=u32::from_le_bytes([wav_22k[28], wav_22k[29], wav_22k[30], wav_22k[31]]);
        let br_44k=u32::from_le_bytes([wav_44k[28], wav_44k[29], wav_44k[30], wav_44k[31]]);
        assert_eq!(br_22k, 44100);
        assert_eq!(br_44k, 88200);
    }
    #[test]
    fn file_size_field_is_total_minus_8(){
        let wav=generate_silent_wav(1000, 22050);
        let file_size=u32::from_le_bytes([wav[4], wav[5], wav[6], wav[7]]);
        assert_eq!(file_size, (wav.len()-8) as u32);
    }
    #[test]
    fn zero_sample_rate_yields_single_sample(){
        let wav=generate_silent_wav(1000, 0);
        let data_size=u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]);
        assert_eq!(data_size, 2);
    }
    #[test]
    fn parse_header_round_trips(){
        let wav=generate_silent_wav(1000, 22050);
        let header=parse_wav_header(&wav).expect("parse");
        assert_eq!(header.sample_rate, 22050);
        assert_eq!(header.channels, 1);
        assert_eq!(header.bits_per_sample, 16);
        assert_eq!(header.data_size, 44100);
    }
    #[test]
    fn parse_header_returns_none_for_short_input(){
        let short=[0u8; 10];
        assert!(parse_wav_header(&short).is_none());
    }
    #[test]
    fn parse_header_returns_none_for_wrong_magic(){
        let mut wav=generate_silent_wav(100, 22050);
        wav[0]=b'X';
        assert!(parse_wav_header(&wav).is_none());
    }
    #[test]
    fn parse_header_returns_none_for_wrong_wave_tag(){
        let mut wav=generate_silent_wav(100, 22050);
        wav[8]=b'X';
        assert!(parse_wav_header(&wav).is_none());
    }
    #[test]
    fn parse_header_returns_none_for_non_pcm_format(){
        let mut wav=generate_silent_wav(100, 22050);
        wav[20]=42;
        wav[21]=0;
        assert!(parse_wav_header(&wav).is_none());
    }
    #[test]
    fn parse_header_returns_none_for_missing_data_tag(){
        let mut wav=generate_silent_wav(100, 22050);
        wav[36]=b'X';
        assert!(parse_wav_header(&wav).is_none());
    }
    #[test]
    fn num_samples_handles_zero_sample_rate(){
        assert_eq!(num_samples(1000, 0), 1);
    }
    #[test]
    fn num_samples_computes_correct_count(){
        assert_eq!(num_samples(1000, 22050), 22050);
        assert_eq!(num_samples(500, 22050), 11025);
        assert_eq!(num_samples(0, 22050), 0);
    }
}
