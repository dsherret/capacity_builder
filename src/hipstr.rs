use std::collections::TryReserveError;

use hipstr::bytes::HipBytes;
use hipstr::bytes::SmallBytes;
use hipstr::bytes::TinyBytes;
use hipstr::inline::InlineBytes;
use hipstr::inline::InlineStr;
use hipstr::str::HipStr;
use hipstr::str::SmallStr;
use hipstr::str::TinyStr;
use hipstr::Backend;

use crate::BytesAppendableValue;
use crate::BytesType;
use crate::BytesTypeMut;
use crate::FmtWriter;
use crate::StringAppendableValue;
use crate::StringType;
use crate::StringTypeMut;

pub struct HipStrMut<'a, B: Backend>(HipStrMutInner<'a, B>);

enum HipStrMutInner<'a, B: Backend> {
  Inline(HipStr<'a, B>),
  Heap(String),
}

impl<'a, B: Backend> StringType for HipStr<'a, B> {
  type MutType = HipStrMut<'a, B>;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    if size <= Self::inline_capacity() {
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
      HipStrMutInner::Heap(s) => Self::from(s),
    }
  }
}

impl<B: Backend> StringTypeMut for HipStrMut<'_, B> {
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

pub struct HipBytesMut<'a, B: Backend>(HipBytesMutInner<'a, B>);

enum HipBytesMutInner<'a, B: Backend> {
  Inline(HipBytes<'a, B>),
  Heap(Vec<u8>),
}

impl<'a, B: Backend> BytesType for HipBytes<'a, B> {
  type MutType = HipBytesMut<'a, B>;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    if size <= Self::inline_capacity() {
      Ok(HipBytesMut(HipBytesMutInner::Inline(HipBytes::new())))
    } else {
      let mut bytes = Vec::new();
      bytes.try_reserve_exact(size)?;
      Ok(HipBytesMut(HipBytesMutInner::Heap(bytes)))
    }
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    match inner.0 {
      HipBytesMutInner::Inline(b) => b,
      HipBytesMutInner::Heap(b) => Self::from(b),
    }
  }
}

impl<B: Backend> BytesTypeMut for HipBytesMut<'_, B> {
  #[inline(always)]
  fn push(&mut self, c: u8) {
    match &mut self.0 {
      HipBytesMutInner::Inline(b) => b.push(c),
      HipBytesMutInner::Heap(b) => b.push(c),
    }
  }

  #[inline(always)]
  fn extend_from_slice(&mut self, bytes: &[u8]) {
    match &mut self.0 {
      HipBytesMutInner::Inline(b) => b.extend_from_slice(bytes),
      HipBytesMutInner::Heap(b) => b.extend_from_slice(bytes),
    }
  }

  #[inline(always)]
  fn len(&self) -> usize {
    match &self.0 {
      HipBytesMutInner::Inline(b) => b.len(),
      HipBytesMutInner::Heap(b) => b.len(),
    }
  }
}

macro_rules! impl_hip_str_mut_and_appendable {
  ($($ty:ty => [$($generics:tt)*]),* $(,)?) => {
    $(
      impl<$($generics)*> StringTypeMut for $ty {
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

      impl<$($generics)*> StringAppendableValue for &$ty {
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

      impl<$($generics)*> BytesAppendableValue for &$ty {
        #[inline(always)]
        fn byte_len(&self) -> usize {
          self.len()
        }

        #[inline(always)]
        fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
          bytes.extend_from_slice(self.as_bytes());
        }
      }
    )*
  };
}

macro_rules! impl_hip_direct_str_type {
  ($($ty:ty => [$($generics:tt)*]),* $(,)?) => {
    $(
      impl<$($generics)*> StringType for $ty {
        type MutType = Self;

        #[inline(always)]
        fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
          Ok(Self::with_capacity(size))
        }

        #[inline(always)]
        fn from_mut(inner: Self::MutType) -> Self {
          inner
        }
      }
    )*
  };
}

macro_rules! impl_hip_bytes_mut_and_appendable {
  ($($ty:ty => [$($generics:tt)*]),* $(,)?) => {
    $(
      impl<$($generics)*> BytesTypeMut for $ty {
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

      impl<$($generics)*> BytesAppendableValue for &$ty {
        #[inline(always)]
        fn byte_len(&self) -> usize {
          self.len()
        }

        #[inline(always)]
        fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
          bytes.extend_from_slice(self.as_slice());
        }
      }
    )*
  };
}

macro_rules! impl_hip_direct_bytes_type {
  ($($ty:ty => [$($generics:tt)*]),* $(,)?) => {
    $(
      impl<$($generics)*> BytesType for $ty {
        type MutType = Self;

        #[inline(always)]
        fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
          Ok(Self::with_capacity(size))
        }

        #[inline(always)]
        fn from_mut(inner: Self::MutType) -> Self {
          inner
        }
      }
    )*
  };
}

impl_hip_str_mut_and_appendable!(
  HipStr<'a, B> => ['a, B: Backend],
  SmallStr<'a, B> => ['a, B: Backend],
  TinyStr<B> => [B: Backend],
);

impl_hip_direct_str_type!(
  SmallStr<'a, B> => ['a, B: Backend],
  TinyStr<B> => [B: Backend],
);

impl_hip_bytes_mut_and_appendable!(
  HipBytes<'a, B> => ['a, B: Backend],
  SmallBytes<'a, B> => ['a, B: Backend],
  TinyBytes<B> => [B: Backend],
);

impl_hip_direct_bytes_type!(
  SmallBytes<'a, B> => ['a, B: Backend],
  TinyBytes<B> => [B: Backend],
);

impl<const N: usize> StringAppendableValue for &InlineStr<N> {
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

impl<const N: usize> BytesAppendableValue for &InlineStr<N> {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self.as_bytes());
  }
}

impl<const N: usize> BytesAppendableValue for &InlineBytes<N> {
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
  use hipstr::inline::InlineBytes;
  use hipstr::inline::InlineStr;
  use hipstr::HipBytes;
  use hipstr::HipStr;
  use hipstr::LocalHipBytes;
  use hipstr::LocalHipStr;
  use hipstr::LocalSmallBytes;
  use hipstr::LocalSmallStr;
  use hipstr::LocalTinyBytes;
  use hipstr::LocalTinyStr;
  use hipstr::SmallBytes;
  use hipstr::SmallStr;
  use hipstr::TinyBytes;
  use hipstr::TinyStr;
  use hipstr::Unique;

  use crate::BytesBuilder;
  use crate::BytesType;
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

  #[test]
  fn builds_generalized_str_and_bytes_types() {
    fn build_with_lifetime<'a>(prefix: &'a str) -> HipStr<'a> {
      let mut s = StringBuilder::<HipStr<'a>>::build(|builder| {
        builder.append(prefix);
        builder.append("-built");
      })
      .unwrap();
      if s.is_empty() {
        s = HipStr::borrowed(prefix);
      }
      s
    }

    let local = String::from("local");
    let built_local = build_with_lifetime(&local);
    assert_eq!(built_local, "local-built");

    let local_hip: LocalHipStr<'_> =
      StringBuilder::<LocalHipStr>::build(|b| b.append("rc-hip")).unwrap();
    let unique_hip =
      StringBuilder::<hipstr::str::HipStr<'_, Unique>>::build(|b| {
        b.append("unique-hip")
      })
      .unwrap();
    let small: SmallStr<'_> =
      StringBuilder::<SmallStr>::build(|b| b.append("small")).unwrap();
    let local_small: LocalSmallStr<'_> =
      StringBuilder::<LocalSmallStr>::build(|b| b.append("lsmall")).unwrap();
    let tiny: TinyStr =
      StringBuilder::<TinyStr>::build(|b| b.append("tiny")).unwrap();
    let local_tiny: LocalTinyStr =
      StringBuilder::<LocalTinyStr>::build(|b| b.append("ltiny")).unwrap();
    let inline_str = InlineStr::<16>::try_from("inline").unwrap();

    let combined = StringBuilder::<String>::build(|b| {
      b.append(&local_hip);
      b.append(',');
      b.append(&unique_hip);
      b.append(',');
      b.append(&small);
      b.append(',');
      b.append(&local_small);
      b.append(',');
      b.append(&tiny);
      b.append(',');
      b.append(&local_tiny);
      b.append(',');
      b.append(&inline_str);
    })
    .unwrap();
    assert_eq!(combined, "rc-hip,unique-hip,small,lsmall,tiny,ltiny,inline");

    assert!(
      <HipBytes<'static> as BytesType>::with_capacity(usize::MAX).is_err()
    );
    let hip_bytes_inline: HipBytes<'_> = BytesBuilder::<HipBytes>::build(|b| {
      b.append(b"hi");
      b.append(b'!');
    })
    .unwrap();
    assert_eq!(hip_bytes_inline.as_slice(), b"hi!");
    assert!(hip_bytes_inline.is_inline());

    let hip_bytes_heap: HipBytes<'_> = BytesBuilder::<HipBytes>::build(|b| {
      for _ in 0..64 {
        b.append(b'z');
      }
    })
    .unwrap();
    assert_eq!(hip_bytes_heap.len(), 64);
    assert!(!hip_bytes_heap.is_inline());

    let local_bytes: LocalHipBytes<'_> =
      BytesBuilder::<LocalHipBytes>::build(|b| b.append(b"lb")).unwrap();
    let unique_bytes =
      BytesBuilder::<hipstr::bytes::HipBytes<'_, Unique>>::build(|b| {
        b.append(b"ub")
      })
      .unwrap();
    let small_bytes: SmallBytes<'_> =
      BytesBuilder::<SmallBytes>::build(|b| b.append(b"sb")).unwrap();
    let local_small_bytes: LocalSmallBytes<'_> =
      BytesBuilder::<LocalSmallBytes>::build(|b| b.append(b"lsb")).unwrap();
    let tiny_bytes: TinyBytes =
      BytesBuilder::<TinyBytes>::build(|b| b.append(b"tb")).unwrap();
    let local_tiny_bytes: LocalTinyBytes =
      BytesBuilder::<LocalTinyBytes>::build(|b| b.append(b"ltb")).unwrap();
    let inline_bytes = InlineBytes::<8>::try_from(b"ib".as_slice()).unwrap();

    let all_bytes = BytesBuilder::<Vec<u8>>::build(|b| {
      b.append(&hip_bytes_inline);
      b.append(&local_bytes);
      b.append(&unique_bytes);
      b.append(&small_bytes);
      b.append(&local_small_bytes);
      b.append(&tiny_bytes);
      b.append(&local_tiny_bytes);
      b.append(&inline_bytes);
      b.append(&inline_str);
    })
    .unwrap();
    assert_eq!(all_bytes, b"hi!lbubsblsbtbltbibinline");
  }
}
