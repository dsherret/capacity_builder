use std::collections::TryReserveError;

use hipstr::HipStr;

use crate::BytesAppendableValue;
use crate::BytesTypeMut;
use crate::FmtWriter;
use crate::StringAppendableValue;
use crate::StringType;
use crate::StringTypeMut;

pub struct HipStrMut(HipStrMutInner);

enum HipStrMutInner {
  Inline(HipStr<'static>),
  Heap(String),
}

impl StringType for HipStr<'static> {
  type MutType = HipStrMut;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    if size <= HipStr::inline_capacity() {
      Ok(HipStrMut(HipStrMutInner::Inline(HipStr::new())))
    } else {
      let mut text = String::new();
      text.try_reserve_exact(size)?;
      Ok(HipStrMut(HipStrMutInner::Heap(text)))
    }
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    match inner.0 {
      HipStrMutInner::Inline(s) => s,
      HipStrMutInner::Heap(s) => HipStr::from(s),
    }
  }
}

impl StringTypeMut for HipStrMut {
  #[inline(always)]
  fn push(&mut self, c: char) {
    match &mut self.0 {
      HipStrMutInner::Inline(s) => s.push(c),
      HipStrMutInner::Heap(s) => s.push(c),
    }
  }

  #[inline(always)]
  fn push_str(&mut self, str: &str) {
    match &mut self.0 {
      HipStrMutInner::Inline(s) => s.push_str(str),
      HipStrMutInner::Heap(s) => s.push_str(str),
    }
  }

  #[inline(always)]
  fn len(&self) -> usize {
    match &self.0 {
      HipStrMutInner::Inline(s) => s.len(),
      HipStrMutInner::Heap(s) => s.len(),
    }
  }
}

impl StringTypeMut for HipStr<'static> {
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

impl StringAppendableValue for &HipStr<'_> {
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

impl BytesAppendableValue for &HipStr<'_> {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self.as_bytes());
  }
}

#[cfg(test)]
mod test {
  use hipstr::HipStr;

  use crate::BytesBuilder;
  use crate::StringBuilder;
  use crate::StringType;

  #[test]
  fn builds() {
    let empty = StringBuilder::<hipstr::HipStr>::build(|_| {}).unwrap();
    assert_eq!(empty, "");
    assert!(empty.is_inline());
    assert!(<HipStr<'static> as StringType>::with_capacity(usize::MAX).is_err());

    let hipstr = HipStr::from(" Testing");
    let text = StringBuilder::<hipstr::HipStr>::build(|builder| {
      builder.append("Hello");
      builder.append(" there!");
      builder.append(&hipstr);
      builder.append(Some(&hipstr));
    })
    .unwrap();
    assert_eq!(text, "Hello there! Testing Testing");
    assert!(!text.is_inline());

    let inline = StringBuilder::<hipstr::HipStr>::build(|builder| {
      assert!(builder.is_empty());
      builder.append("short");
      builder.append('!');
      assert_eq!(builder.len(), 6);
    })
    .unwrap();
    assert_eq!(inline, "short!");
    assert!(inline.is_inline());

    let large = StringBuilder::<hipstr::HipStr>::build(|builder| {
      for _ in 0..64 {
        builder.append('a');
      }
      builder.append("end");
      assert_eq!(builder.len(), 67);
    })
    .unwrap();
    assert_eq!(large.as_str(), format!("{}end", "a".repeat(64)));
    assert!(!large.is_inline());

    let exact_inline = "x".repeat(HipStr::inline_capacity());
    let built_inline = StringBuilder::<hipstr::HipStr>::build(|builder| {
      builder.append(&exact_inline);
    })
    .unwrap();
    assert_eq!(built_inline.as_str(), exact_inline);
    assert!(built_inline.is_inline());

    let just_heap = "x".repeat(HipStr::inline_capacity() + 1);
    let built_heap = StringBuilder::<hipstr::HipStr>::build(|builder| {
      builder.append(&just_heap);
    })
    .unwrap();
    assert_eq!(built_heap.as_str(), just_heap);
    assert!(!built_heap.is_inline());

    let owned = String::from(" Borrowed");
    let borrowed_hipstr = HipStr::borrowed(&owned);

    let bytes = BytesBuilder::<Vec<u8>>::build(|builder| {
      builder.append(&hipstr);
      builder.append(Some(&borrowed_hipstr));
    })
    .unwrap();
    assert_eq!(bytes, b" Testing Borrowed");

    struct DisplayHip<'a, 'b>(&'a HipStr<'b>);
    impl std::fmt::Display for DisplayHip<'_, '_> {
      fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        StringBuilder::fmt(f, |builder| {
          builder.append(self.0);
          builder.append(Some(self.0));
        })
      }
    }
    assert_eq!(
      format!("{}", DisplayHip(&borrowed_hipstr)),
      " Borrowed Borrowed"
    );
  }
}
