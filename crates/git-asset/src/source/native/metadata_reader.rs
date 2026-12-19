use git_asset_core::Object;
use git_asset_model_contract::revisions::{Error, Reader};
use git_asset_read_contract::{ByteSource, Error as StoreError};
use std::io::{Read, Seek};

mod compat;
pub use compat::CacheMetadataReader;

/// Reads bounded revision metadata from an explicitly supplied verified byte source.
pub struct MetadataReader<S> {
    source: Option<S>,
    failure: Option<String>,
}
impl<S: ByteSource> MetadataReader<S> {
    pub fn from_source(source: Option<S>) -> Self {
        Self {
            source,
            failure: None,
        }
    }

    pub fn take_failure(&mut self) -> Option<String> {
        self.failure.take()
    }
}
impl<S: ByteSource> Reader for MetadataReader<S> {
    fn read(&mut self, object: &Object, maximum: usize) -> Result<Vec<u8>, Error> {
        let maximum = maximum.min(16 * 1024 * 1024);
        if object.bytes > maximum as u64 {
            return Err(Error::Budget);
        }
        let Some(source) = &mut self.source else {
            self.failure = Some("history requires explicit byte_source profile".into());
            return Err(Error::Missing);
        };
        let mut held = match source.open_verified(object) {
            Ok(held) => held,
            Err(StoreError::Budget) => return Err(Error::Budget),
            Err(StoreError::Integrity) => return Err(Error::Pin),
            Err(StoreError::Missing) => return Err(Error::Missing),
            Err(error) => {
                self.failure = Some(format!("history byte source: {error}"));
                return Err(Error::Missing);
            }
        };
        let mut raw = Vec::new();
        if held.rewind().is_err() || held.take(maximum as u64 + 1).read_to_end(&mut raw).is_err() {
            self.failure = Some("cannot read verified history metadata".into());
            return Err(Error::Pin);
        }
        Ok(raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    struct SyntheticSource {
        result: Result<Cursor<Vec<u8>>, StoreError>,
        opens: usize,
    }

    impl ByteSource for SyntheticSource {
        type Reader = Cursor<Vec<u8>>;

        fn open_verified(&mut self, _: &Object) -> Result<Self::Reader, StoreError> {
            self.opens += 1;
            self.result.clone()
        }
    }

    #[test]
    fn metadata_reader_bounds_requests_before_opening_injected_source() {
        let bytes = b"bounded fixture".to_vec();
        let object = Object::from_bytes(&bytes);
        let mut held = Cursor::new(bytes.clone());
        held.set_position(held.get_ref().len() as u64);
        let mut reader = MetadataReader::from_source(Some(SyntheticSource {
            result: Ok(held),
            opens: 0,
        }));

        assert!(matches!(reader.read(&object, 3), Err(Error::Budget)));
        assert_eq!(reader.source.as_ref().unwrap().opens, 0);
        assert_eq!(reader.read(&object, bytes.len()).unwrap(), bytes);
        assert_eq!(reader.source.as_ref().unwrap().opens, 1);
    }

    #[test]
    fn metadata_reader_preserves_injected_provider_refusal() {
        let object = Object::from_bytes(b"bounded fixture");
        let mut reader = MetadataReader::from_source(Some(SyntheticSource {
            result: Err(StoreError::Denied),
            opens: 0,
        }));

        assert!(matches!(reader.read(&object, 64), Err(Error::Missing)));
        assert_eq!(
            reader.take_failure().as_deref(),
            Some("history byte source: Denied")
        );
        assert!(reader.take_failure().is_none());
    }
}
