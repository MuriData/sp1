//! SP1 uses little-endian, fixed-width integers, including u64 sequence lengths.
//! Both sides of the executor pipe and the guest must use this same wire format.

use std::io::{Read, Write};

use bincode_next::config::legacy;
pub use bincode_next::error::{DecodeError, EncodeError};
use serde::{de::DeserializeOwned, Serialize};

/// Encode a value for a byte-oriented channel.
pub fn encode<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, EncodeError> {
    bincode_next::serde::encode_to_vec(value, legacy())
}

/// Stream one value without buffering an entire proof in memory.
pub fn write(mut writer: impl Write, value: &(impl Serialize + ?Sized)) -> Result<(), EncodeError> {
    bincode_next::serde::encode_into_std_write(value, &mut writer, legacy()).map(|_| ())
}

/// Count the encoded bytes without allocating a buffer for the proof.
pub fn encoded_size(value: &impl Serialize) -> Result<u64, EncodeError> {
    let count = bincode_next::serde::encode_into_std_write(value, &mut std::io::sink(), legacy())?;
    Ok(count as u64)
}

/// Read one value, leaving subsequent messages in the stream.
pub fn read<T: DeserializeOwned>(mut reader: impl Read) -> Result<T, DecodeError> {
    bincode_next::serde::decode_from_std_read(&mut reader, legacy())
}

/// Decode the first value in a buffer and report the number of bytes it consumed.
pub fn decode_prefix<T: DeserializeOwned>(bytes: &[u8]) -> Result<(T, usize), DecodeError> {
    bincode_next::serde::decode_from_slice(bytes, legacy())
}

/// Decode a value using SP1's prefix semantics. Framed protocols that require
/// exact consumption must compare the length returned by [decode_prefix].
pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, DecodeError> {
    decode_prefix(bytes).map(|(value, _)| value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_width_stream_preserves_message_boundaries() {
        let value = (0x12345678_u32, vec![1_u16, 2]);
        let bytes = [0x78, 0x56, 0x34, 0x12, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 2, 0];
        assert_eq!(encode(&value).unwrap(), bytes);
        assert_eq!(encoded_size(&value).unwrap(), bytes.len() as u64);
        let mut stream = Vec::new();
        write(&mut stream, &value).unwrap();
        write(&mut stream, &42_u32).unwrap();
        assert_eq!(stream[..bytes.len()], bytes);
        assert_eq!(decode_prefix(&stream).unwrap(), (value.clone(), bytes.len()));
        let mut cursor = stream.as_slice();
        assert_eq!(read::<(u32, Vec<u16>)>(&mut cursor).unwrap(), value);
        assert_eq!(read::<u32>(cursor).unwrap(), 42);
        assert!(decode::<(u32, Vec<u16>)>(&bytes[..15]).is_err());
    }
}
