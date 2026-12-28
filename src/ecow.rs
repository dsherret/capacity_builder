use std::collections::TryReserveError;

use ecow::EcoBytes;
use ecow::EcoString;
use ecow::EcoVec;

use crate::BytesAppendableValue;
use crate::BytesType;
use crate::BytesTypeMut;
use crate::FmtWriter;
use crate::StringAppendableValue;
use crate::StringType;
use crate::StringTypeMut;

impl StringType for EcoString {
  type MutType = EcoString;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    Ok(EcoString::with_capacity(size))
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    inner
  }
}

impl StringTypeMut for EcoString {
  #[inline(always)]
  fn push(&mut self, c: char) {
    self.push(c);
  }

  #[inline(always)]
  fn push_str(&mut self, str: &str) {
    self.push_str(str);
  }

  #[inline(always)]
  fn len(&self) -> usize {
    self.len()
  }
}

impl StringAppendableValue for &EcoString {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TString: StringTypeMut>(&self, text: &mut TString) {
    text.push_str(self.as_str());
  }

  #[inline(always)]
  fn write_to_formatter(
    &self,
    fmt: &mut std::fmt::Formatter<'_>,
  ) -> std::fmt::Result {
    fmt.write_str(self.as_str())
  }

  #[inline(always)]
  fn write_to_fmt_writer(
    &self,
    writer: &mut FmtWriter<'_>,
  ) -> Result<usize, std::fmt::Error> {
    let s = self.as_str();
    writer.write_str(s)?;
    Ok(s.len())
  }
}

impl BytesAppendableValue for &EcoString {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self.as_bytes());
  }
}

impl BytesType for EcoBytes {
  type MutType = EcoBytes;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    Ok(EcoBytes::with_capacity(size))
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    inner
  }
}

impl BytesTypeMut for EcoBytes {
  #[inline(always)]
  fn push(&mut self, c: u8) {
    self.push(c);
  }

  #[inline(always)]
  fn extend_from_slice(&mut self, bytes: &[u8]) {
    self.extend_from_slice(bytes);
  }

  #[inline(always)]
  fn len(&self) -> usize {
    self.len()
  }
}

impl BytesAppendableValue for &EcoBytes {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self.as_slice());
  }
}

impl BytesType for EcoVec<u8> {
  type MutType = EcoVec<u8>;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    Ok(EcoVec::with_capacity(size))
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    inner
  }
}

impl BytesTypeMut for EcoVec<u8> {
  #[inline(always)]
  fn push(&mut self, c: u8) {
    self.push(c);
  }

  #[inline(always)]
  fn extend_from_slice(&mut self, bytes: &[u8]) {
    self.extend_from_slice(bytes);
  }

  #[inline(always)]
  fn len(&self) -> usize {
    self.len()
  }
}

impl BytesAppendableValue for &EcoVec<u8> {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self.as_slice());
  }
}

#[cfg(test)]
mod test {
  use ecow::EcoBytes;
  use ecow::EcoString;
  use ecow::EcoVec;

  use crate::BytesBuilder;
  use crate::StringBuilder;

  #[test]
  fn builds() {
    let eco_string = EcoString::from(" Testing");
    let text = StringBuilder::<EcoString>::build(|builder| {
      builder.append("Hello");
      builder.append(" there!");
      builder.append(&eco_string);
      builder.append(Some(&eco_string));
    })
    .unwrap();
    assert_eq!(text, "Hello there! Testing Testing");

    let bytes = BytesBuilder::<Vec<u8>>::build(|builder| {
      builder.append(&eco_string);
      builder.append(Some(&eco_string));
    })
    .unwrap();
    assert_eq!(bytes, b" Testing Testing");

    struct DisplayEco<'a>(&'a EcoString);
    impl std::fmt::Display for DisplayEco<'_> {
      fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        StringBuilder::fmt(f, |builder| {
          builder.append(self.0);
          builder.append(Some(self.0));
        })
      }
    }
    assert_eq!(format!("{}", DisplayEco(&eco_string)), " Testing Testing");

    let eco_bytes = BytesBuilder::<EcoBytes>::build(|builder| {
      builder.append("hi");
      builder.append(b'!');
    })
    .unwrap();
    assert_eq!(eco_bytes.as_slice(), b"hi!");

    let eco_vec = BytesBuilder::<EcoVec<u8>>::build(|builder| {
      builder.append(&eco_bytes);
      builder.append(Some(&eco_bytes));
      builder.append(b'?');
    })
    .unwrap();
    assert_eq!(eco_vec.as_slice(), b"hi!hi!?");

    let combined = BytesBuilder::<Vec<u8>>::build(|builder| {
      builder.append(&eco_vec);
      builder.append(Some(&eco_vec));
    })
    .unwrap();
    assert_eq!(combined, b"hi!hi!?hi!hi!?");
  }
}
