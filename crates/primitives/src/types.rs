use alloc::{sync::Arc, vec::Vec};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

#[derive(Debug, Clone, Copy)]
pub enum RecursionProgramType {
    Core,
    Deferred,
    Compress,
    Shrink,
    Wrap,
}

/// A buffer of serializable/deserializable objects.                                              
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Buffer {
    pub data: Vec<u8>,
    #[serde(skip)]
    pub ptr: usize,
}

impl Buffer {
    pub const fn new() -> Self {
        Self { data: Vec::new(), ptr: 0 }
    }

    pub fn from(data: &[u8]) -> Self {
        Self { data: data.to_vec(), ptr: 0 }
    }

    /// Set the position ptr to the beginning of the buffer.                                      
    pub fn head(&mut self) {
        self.ptr = 0;
    }

    /// Read the serializable object from the buffer.                                             
    pub fn read<T: Serialize + DeserializeOwned>(&mut self) -> T {
        let (result, consumed) =
            sp1_codec::decode_prefix(&self.data[self.ptr..]).expect("failed to deserialize");
        self.ptr += consumed;
        result
    }

    pub fn read_slice(&mut self, slice: &mut [u8]) {
        slice.copy_from_slice(&self.data[self.ptr..self.ptr + slice.len()]);
        self.ptr += slice.len();
    }

    /// Write the serializable object from the buffer.                                            
    pub fn write<T: Serialize>(&mut self, data: &T) {
        let mut tmp = Vec::new();
        sp1_codec::write(&mut tmp, data).expect("serialization failed");
        self.data.extend(tmp);
    }

    /// Write the slice of bytes to the buffer.                                                   
    pub fn write_slice(&mut self, slice: &[u8]) {
        self.data.extend_from_slice(slice);
    }
}

impl Default for Buffer {
    fn default() -> Self {
        Self::new()
    }
}

/// A type that represents an ELF binary, always cheap to clone.
#[derive(Debug, Clone)]
pub enum Elf {
    /// The ELF binary for the program.
    Static(&'static [u8]),
    /// ELF bytes owned at runtime, read from disk or deserialized.
    Dynamic(Arc<[u8]>),
}

impl Serialize for Elf {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        <[u8]>::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for Elf {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let bytes: Vec<u8> = Deserialize::deserialize(deserializer)?;
        Ok(Self::Dynamic(bytes.into()))
    }
}

impl From<Arc<[u8]>> for Elf {
    fn from(elf: Arc<[u8]>) -> Self {
        Self::Dynamic(elf)
    }
}

impl From<Vec<u8>> for Elf {
    fn from(elf: Vec<u8>) -> Self {
        Self::Dynamic(elf.into())
    }
}

impl From<&[u8]> for Elf {
    fn from(elf: &[u8]) -> Self {
        Self::Dynamic(elf.into())
    }
}

impl core::ops::Deref for Elf {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        match self {
            Self::Static(elf) => elf,
            Self::Dynamic(elf) => elf.as_ref(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_elf_serde_roundtrip() {
        for elf in [Elf::Static(&[1, 2, 3]), Elf::from(alloc::vec![4, 5, 6])] {
            let bytes = sp1_codec::encode(&elf).unwrap();
            let decoded: Elf = sp1_codec::decode(&bytes).unwrap();
            assert!(matches!(decoded, Elf::Dynamic(_)), "{elf:?}");
            assert_eq!(&*decoded, &*elf, "{elf:?}");
        }
    }
}
