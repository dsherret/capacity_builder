use std::borrow::Cow;
use std::collections::TryReserveError;
use std::fmt::Write;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::Arc;

#[cfg(feature = "ecow")]
pub mod ecow;
#[cfg(feature = "hipstr")]
pub mod hipstr;

pub use capacity_builder_macros::CapacityDisplay;

macro_rules! impl_str_appendable_value {
  ($($t:ty),* $(,)?) => {
    $(
      impl StringAppendableValue for $t {
        #[inline(always)]
        fn byte_len(&self) -> usize {
          self.len()
        }

        #[inline(always)]
        fn push_to<TString: StringTypeMut>(&self, text: &mut TString) {
          text.push_str(self);
        }

        #[inline(always)]
        fn write_to_formatter(
          &self,
          fmt: &mut std::fmt::Formatter<'_>,
        ) -> std::fmt::Result {
          fmt.write_str(self)
        }

        #[inline(always)]
        fn write_to_fmt_writer(
          &self,
          writer: &mut FmtWriter<'_>,
        ) -> Result<usize, std::fmt::Error> {
          writer.write_str(self)?;
          Ok(self.len())
        }
      }

      impl BytesAppendableValue for $t {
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

macro_rules! impl_bytes_slice_appendable_value {
  ($($t:ty),* $(,)?) => {
    $(
      impl BytesAppendableValue for $t {
        #[inline(always)]
        fn byte_len(&self) -> usize {
          self.len()
        }

        #[inline(always)]
        fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
          bytes.extend_from_slice(self);
        }
      }
    )*
  };
}

macro_rules! impl_appendable_for_int {
  (signed_8: $t:ty) => {
    impl_appendable_for_int!(@common $t, value => {
      let abs = value.unsigned_abs();
      1 + usize::from(abs >= 10)
        + usize::from(abs >= 100)
        + usize::from(value < 0)
    });
  };
  (unsigned_8: $t:ty) => {
    impl_appendable_for_int!(@common $t, value => {
      1 + usize::from(value >= 10) + usize::from(value >= 100)
    });
  };
  (signed: $($t:ty),*) => {
    $(
      impl_appendable_for_int!(@common $t, value => {
        // bitwise OR with 1 preserves ilog10 for all n >= 1 (every 10^k - 1 is
        // odd and every 10^k for k >= 1 is even) and maps 0 -> 1 so ilog10
        // avoids a zero-check branch
        ((value.unsigned_abs() | 1).ilog10() as usize)
          + 1
          + usize::from(value < 0)
      });
    )*
  };
  (unsigned: $($t:ty),*) => {
    $(
      impl_appendable_for_int!(@common $t, value => {
        ((value | 1).ilog10() as usize) + 1
      });
    )*
  };
  (signed_128: $t:ty) => {
    impl_appendable_for_int!(@common $t, value => {
      let abs = value.unsigned_abs();
      let digits = if abs <= u64::MAX as u128 {
        (((abs as u64) | 1).ilog10() as usize) + 1
      } else {
        (abs.ilog10() as usize) + 1
      };
      digits + usize::from(value < 0)
    });
  };
  (unsigned_128: $t:ty) => {
    impl_appendable_for_int!(@common $t, value => {
      if value <= u64::MAX as u128 {
        (((value as u64) | 1).ilog10() as usize) + 1
      } else {
        (value.ilog10() as usize) + 1
      }
    });
  };
  (@common $t:ty, $value:ident => $byte_len:expr) => {
    impl EndianBytesAppendable for $t {
      #[inline(always)]
      fn byte_len(&self) -> usize {
        std::mem::size_of::<$t>()
      }

      #[inline(always)]
      fn push_le_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
        bytes.extend_from_slice(&self.to_le_bytes());
      }

      #[inline(always)]
      fn push_be_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
        bytes.extend_from_slice(&self.to_be_bytes());
      }
    }

    impl StringAppendableValue for $t {
      #[inline]
      fn byte_len(&self) -> usize {
        let $value = *self;
        $byte_len
      }

      #[inline]
      fn push_to<TString: StringTypeMut>(&self, text: &mut TString) {
        // no need to reuse buffers as per the documentation
        // and as found in my benchmarks
        let mut buffer = itoa::Buffer::new();
        let s = buffer.format(*self);
        text.push_str(s);
      }

      #[inline]
      fn write_to_formatter(
        &self,
        fmt: &mut std::fmt::Formatter<'_>,
      ) -> std::fmt::Result {
        let mut buffer = itoa::Buffer::new();
        let s = buffer.format(*self);
        fmt.write_str(s)
      }

      #[inline]
      fn write_to_fmt_writer(
        &self,
        writer: &mut FmtWriter<'_>,
      ) -> Result<usize, std::fmt::Error> {
        let mut buffer = itoa::Buffer::new();
        let s = buffer.format(*self);
        writer.write_str(s)?;
        Ok(s.len())
      }
    }
  };
}

pub trait StringAppendable<'a> {
  fn append_to_builder<TString: StringType>(
    self,
    builder: &mut StringBuilder<'a, TString>,
  );
}

impl<'a, T> StringAppendable<'a> for T
where
  T: StringAppendableValue,
{
  #[inline(always)]
  fn append_to_builder<TString: StringType>(
    self,
    builder: &mut StringBuilder<'a, TString>,
  ) {
    builder.append_value(self);
  }
}

pub trait StringType: Sized {
  type MutType: StringTypeMut;

  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError>;
  fn from_mut(inner: Self::MutType) -> Self;
}

pub trait StringTypeMut {
  fn push(&mut self, c: char);
  fn push_str(&mut self, str: &str);
  fn len(&self) -> usize;
  #[inline(always)]
  fn is_empty(&self) -> bool {
    self.len() == 0
  }
}

impl StringType for String {
  type MutType = String;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    let mut text = String::new();
    text.try_reserve_exact(size)?;
    Ok(text)
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    inner
  }
}

impl StringTypeMut for String {
  #[inline(always)]
  fn push(&mut self, c: char) {
    String::push(self, c)
  }

  #[inline(always)]
  fn push_str(&mut self, str: &str) {
    String::push_str(self, str)
  }

  #[inline(always)]
  fn len(&self) -> usize {
    String::len(self)
  }
}

impl StringType for Box<str> {
  type MutType = String;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    let mut text = String::new();
    text.try_reserve_exact(size)?;
    Ok(text)
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    inner.into_boxed_str()
  }
}

impl StringType for Rc<str> {
  type MutType = String;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    let mut text = String::new();
    text.try_reserve_exact(size)?;
    Ok(text)
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    Rc::from(inner)
  }
}

impl StringType for Arc<str> {
  type MutType = String;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    let mut text = String::new();
    text.try_reserve_exact(size)?;
    Ok(text)
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    Arc::from(inner)
  }
}

impl StringType for Cow<'_, str> {
  type MutType = String;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    let mut text = String::new();
    text.try_reserve_exact(size)?;
    Ok(text)
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    Cow::Owned(inner)
  }
}

pub trait StringAppendableValue {
  fn byte_len(&self) -> usize;
  fn push_to<TString: StringTypeMut>(&self, text: &mut TString);
  fn write_to_formatter(
    &self,
    fmt: &mut std::fmt::Formatter<'_>,
  ) -> std::fmt::Result;

  #[doc(hidden)]
  #[inline(always)]
  fn write_to_fmt_writer(
    &self,
    writer: &mut FmtWriter<'_>,
  ) -> Result<usize, std::fmt::Error> {
    writer.with_formatter(&mut |fmt| self.write_to_formatter(fmt))?;
    Ok(self.byte_len())
  }
}

pub trait BytesType: Sized {
  type MutType: BytesTypeMut;

  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError>;
  fn from_mut(inner: Self::MutType) -> Self;
}

pub trait BytesTypeMut: Sized {
  fn push(&mut self, c: u8);
  fn extend_from_slice(&mut self, bytes: &[u8]);
  fn len(&self) -> usize;
  #[inline(always)]
  fn is_empty(&self) -> bool {
    self.len() == 0
  }
}

impl BytesType for Vec<u8> {
  type MutType = Vec<u8>;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(size)?;
    Ok(bytes)
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    inner
  }
}

impl BytesType for Box<[u8]> {
  type MutType = Vec<u8>;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(size)?;
    Ok(bytes)
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    inner.into_boxed_slice()
  }
}

impl BytesType for Rc<[u8]> {
  type MutType = Vec<u8>;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(size)?;
    Ok(bytes)
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    Rc::from(inner)
  }
}

impl BytesType for Arc<[u8]> {
  type MutType = Vec<u8>;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(size)?;
    Ok(bytes)
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    Arc::from(inner)
  }
}

impl BytesType for Cow<'_, [u8]> {
  type MutType = Vec<u8>;

  #[inline(always)]
  fn with_capacity(size: usize) -> Result<Self::MutType, TryReserveError> {
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(size)?;
    Ok(bytes)
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    Cow::Owned(inner)
  }
}

impl BytesTypeMut for Vec<u8> {
  #[inline(always)]
  fn push(&mut self, c: u8) {
    self.push(c)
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

pub trait BytesAppendable<'a> {
  fn append_to_builder<TBytes: BytesType>(
    self,
    builder: &mut BytesBuilder<'a, TBytes>,
  );
}

pub trait BytesAppendableValue {
  fn byte_len(&self) -> usize;
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes);
}

impl<'a, T: BytesAppendableValue> BytesAppendable<'a> for T {
  #[inline(always)]
  fn append_to_builder<TBytes: BytesType>(
    self,
    builder: &mut BytesBuilder<'a, TBytes>,
  ) {
    match &mut builder.bytes {
      Some(b) => self.push_to(b),
      None => builder.capacity += self.byte_len(),
    }
  }
}

pub trait EndianBytesAppendable {
  fn byte_len(&self) -> usize;
  fn push_le_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes);
  fn push_be_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes);
}

impl_str_appendable_value!(
  &str,
  &String,
  &Box<str>,
  &Rc<str>,
  &Arc<str>,
  &Cow<'_, str>,
);

impl_bytes_slice_appendable_value!(
  &Box<[u8]>,
  &Rc<[u8]>,
  &Arc<[u8]>,
  &Cow<'_, [u8]>,
);

impl_appendable_for_int!(signed_8: i8);
impl_appendable_for_int!(signed: i16, i32, i64, isize);
impl_appendable_for_int!(signed_128: i128);
impl_appendable_for_int!(unsigned_8: u8);
impl_appendable_for_int!(unsigned: u16, u32, u64, usize);
impl_appendable_for_int!(unsigned_128: u128);

impl StringAppendableValue for char {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len_utf8()
  }

  #[inline(always)]
  fn push_to<TString: StringTypeMut>(&self, text: &mut TString) {
    text.push(*self);
  }

  #[inline(always)]
  fn write_to_formatter(
    &self,
    fmt: &mut std::fmt::Formatter<'_>,
  ) -> std::fmt::Result {
    Write::write_char(fmt, *self)
  }

  #[inline(always)]
  fn write_to_fmt_writer(
    &self,
    writer: &mut FmtWriter<'_>,
  ) -> Result<usize, std::fmt::Error> {
    writer.write_char(*self)?;
    Ok(self.len_utf8())
  }
}

impl BytesAppendableValue for char {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len_utf8()
  }

  #[inline]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    if self.is_ascii() {
      bytes.push(*self as u8);
    } else {
      let mut buffer = [0; 4];
      let encoded = self.encode_utf8(&mut buffer);
      bytes.extend_from_slice(encoded.as_bytes());
    }
  }
}

impl<T: StringAppendableValue> StringAppendableValue for Option<T> {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    match self {
      Some(value) => value.byte_len(),
      None => 0,
    }
  }

  #[inline(always)]
  fn push_to<TString: StringTypeMut>(&self, text: &mut TString) {
    if let Some(value) = self {
      value.push_to(text);
    }
  }

  #[inline(always)]
  fn write_to_formatter(
    &self,
    fmt: &mut std::fmt::Formatter<'_>,
  ) -> std::fmt::Result {
    if let Some(value) = self {
      value.write_to_formatter(fmt)
    } else {
      Ok(())
    }
  }

  #[inline(always)]
  fn write_to_fmt_writer(
    &self,
    writer: &mut FmtWriter<'_>,
  ) -> Result<usize, std::fmt::Error> {
    if let Some(value) = self {
      value.write_to_fmt_writer(writer)
    } else {
      Ok(0)
    }
  }
}

impl<T: BytesAppendableValue> BytesAppendableValue for Option<T> {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    match self {
      Some(value) => value.byte_len(),
      None => 0,
    }
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    if let Some(value) = self {
      value.push_to(bytes);
    }
  }
}

impl BytesAppendableValue for &Vec<u8> {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self)
  }
}

impl BytesAppendableValue for u8 {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    1
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.push(*self)
  }
}

impl BytesAppendableValue for [u8] {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self)
  }
}

impl BytesAppendableValue for &[u8] {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self)
  }
}

impl<const N: usize> BytesAppendableValue for [u8; N] {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    N
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self);
  }
}

impl<const N: usize> BytesAppendableValue for &[u8; N] {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    N
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(*self);
  }
}

enum Mode<'a, TStringMut> {
  Capacity(usize),
  Text(TStringMut),
  Format(FormatState<'a>),
}

pub struct StringBuilder<'a, TString: StringType = String> {
  mode: Mode<'a, TString::MutType>,
}

impl StringBuilder<'_, String> {
  /// Formats the string using the provided formatter.
  ///
  /// If an error occurs, the error is stored and surfaced
  /// at the end. The remaining `append` calls are then ignored.
  #[inline(always)]
  pub fn fmt<'a>(
    fmt: &'a mut std::fmt::Formatter<'_>,
    build: impl FnOnce(&mut StringBuilder<'a, String>),
  ) -> std::fmt::Result {
    let mut state = StringBuilder {
      mode: Mode::Format(FormatState::new(fmt)),
    };
    build(&mut state);
    let Mode::Format(format_state) = state.mode else {
      fmt_builder_replaced_panic();
    };
    if format_state.has_error() {
      Err(std::fmt::Error)
    } else {
      Ok(())
    }
  }
}

impl<'a, TString: StringType> StringBuilder<'a, TString> {
  #[inline(always)]
  pub fn build(
    build: impl Fn(&mut StringBuilder<'a, TString>),
  ) -> Result<TString, TryReserveError> {
    let mut state = StringBuilder {
      mode: Mode::Capacity(0),
    };
    build(&mut state);
    let Mode::Capacity(capacity) = state.mode else {
      string_builder_replaced_panic();
    };
    let text = TString::with_capacity(capacity)?;
    state.mode = Mode::Text(text);
    build(&mut state);
    let Mode::Text(text) = state.mode else {
      string_builder_replaced_panic();
    };
    debug_assert_eq!(capacity, text.len());
    Ok(TString::from_mut(text))
  }

  /// Gets the current length of the builder.
  ///
  /// On the first pass this will be the current calculated capacity and
  /// on the second pass it will be the current length of the string.
  #[inline]
  pub fn len(&self) -> usize {
    match &self.mode {
      Mode::Text(t) => t.len(),
      Mode::Capacity(capacity) => *capacity,
      Mode::Format(state) => state.len(),
    }
  }

  /// Gets whether the builder currently has a length of 0.
  #[inline]
  pub fn is_empty(&self) -> bool {
    self.len() == 0
  }

  #[inline(always)]
  pub fn append(&mut self, value: impl StringAppendable<'a> + 'a) {
    value.append_to_builder(self);
  }

  #[inline]
  pub fn append_with_replace(&mut self, value: &'a str, from: &str, to: &str) {
    if from == to || from.len() > value.len() {
      self.append(value);
      return;
    }

    match &mut self.mode {
      Mode::Text(buffer) => push_with_replace(buffer, value, from, to),
      Mode::Format(state) => {
        if !state.has_error() {
          let mut size = 0;
          let result = state.fmt.with_formatter(&mut |fmt| {
            size = format_with_replace(fmt, value, from, to)?;
            Ok(())
          });
          match result {
            Ok(()) => state.add_len_no_err(size),
            Err(_) => {
              state.record_error(calculate_replace_capacity(value, from, to));
            }
          }
        } else {
          state.add_len(calculate_replace_capacity(value, from, to));
        }
      }
      Mode::Capacity(capacity) => {
        *capacity =
          capacity.saturating_add(calculate_replace_capacity(value, from, to));
      }
    }
  }

  /// Appends an owned value whose size is known on the first pass.
  ///
  /// WARNING: Be very careful using this as you might accidentally cause
  /// a reallocation. In debug mode this will panic when the size does not
  /// equal the built value.
  #[inline]
  pub fn append_owned_unsafe<TStringRef: AsRef<str>>(
    &mut self,
    size: usize,
    build: impl FnOnce() -> TStringRef,
  ) {
    match &mut self.mode {
      Mode::Text(t) => {
        let text = build();
        let text = text.as_ref();
        debug_assert_eq!(
          text.len(),
          size,
          "append_owned_unsafe used where size was not equal! This will cause a reallocation in release mode."
        );
        t.push_str(text);
      }
      Mode::Capacity(capacity) => *capacity += size,
      Mode::Format(state) => {
        if !state.has_error() {
          let text = build();
          let text = text.as_ref();
          debug_assert_eq!(
            text.len(),
            size,
            "append_owned_unsafe used where size was not equal!"
          );
          if state.fmt.write_str(text).is_err() {
            state.record_error(size);
          } else {
            state.add_len_no_err(size);
          }
        } else {
          state.add_len(size);
        }
      }
    }
  }

  #[inline(always)]
  fn append_value(&mut self, value: impl StringAppendableValue) {
    match &mut self.mode {
      Mode::Text(t) => value.push_to(t),
      Mode::Capacity(capacity) => *capacity += value.byte_len(),
      Mode::Format(state) => {
        if !state.has_error() {
          match value.write_to_fmt_writer(&mut FmtWriter(state.fmt)) {
            Ok(len) => state.add_len_no_err(len),
            Err(_) => state.record_error(value.byte_len()),
          }
        } else {
          state.add_len(value.byte_len());
        }
      }
    }
  }
}

/// Helper method for converting an appendable value to a string.
#[inline]
pub fn appendable_to_string<'a, TString: StringType>(
  value: impl StringAppendable<'a> + Copy + 'a,
) -> TString {
  StringBuilder::<TString>::build(|builder| builder.append(value)).unwrap()
}

/// Helper method for converting an appendable value to bytes.
#[inline]
pub fn appendable_to_bytes<'a, TBytes: BytesType>(
  value: impl BytesAppendable<'a> + Copy + 'a,
) -> TBytes {
  BytesBuilder::<TBytes>::build(|builder| builder.append(value)).unwrap()
}

pub struct BytesBuilder<'a, TBytes: BytesType = Vec<u8>> {
  capacity: usize,
  bytes: Option<TBytes::MutType>,
  _phantom: PhantomData<&'a ()>,
}

impl<'a, TBytes: BytesType> BytesBuilder<'a, TBytes> {
  #[inline(always)]
  pub fn build(
    build: impl Fn(&mut BytesBuilder<'a, TBytes>),
  ) -> Result<TBytes, TryReserveError> {
    let mut builder = BytesBuilder {
      bytes: None,
      capacity: 0,
      _phantom: PhantomData,
    };
    build(&mut builder);
    if builder.bytes.is_some() {
      bytes_builder_replaced_panic();
    }
    let bytes = TBytes::with_capacity(builder.capacity)?;
    builder.bytes = Some(bytes);
    build(&mut builder);
    let Some(bytes) = builder.bytes else {
      bytes_builder_replaced_panic();
    };
    debug_assert_eq!(builder.capacity, bytes.len());
    Ok(TBytes::from_mut(bytes))
  }

  /// Gets the current length of the builder.
  ///
  /// On the first pass this will be the current calculated capacity and
  /// on the second pass it will be the current length of the bytes.
  #[inline]
  pub fn len(&self) -> usize {
    self
      .bytes
      .as_ref()
      .map(|t| t.len())
      .unwrap_or(self.capacity)
  }

  /// Gets whether the builder currently has a length of 0.
  #[inline]
  pub fn is_empty(&self) -> bool {
    self.len() == 0
  }

  #[inline(always)]
  pub fn append(&mut self, value: impl BytesAppendable<'a> + 'a) {
    value.append_to_builder(self);
  }

  /// Appends a number in big-endian byte order.
  ///
  /// WARNING: Rust defaults to i32 for integer literals. It's probably
  /// best to always specify the type of number.
  #[inline(always)]
  pub fn append_be<T: EndianBytesAppendable + 'a>(&mut self, value: T) {
    match &mut self.bytes {
      Some(b) => value.push_be_to(b),
      None => self.capacity += value.byte_len(),
    }
  }

  /// Appends a number in little-endian byte order.
  ///
  /// WARNING: Rust defaults to i32 for integer literals. It's probably
  /// best to always specify the type of number.
  #[inline(always)]
  pub fn append_le<T: EndianBytesAppendable + 'a>(&mut self, value: T) {
    match &mut self.bytes {
      Some(b) => value.push_le_to(b),
      None => self.capacity += value.byte_len(),
    }
  }
}

#[doc(hidden)]
pub struct FmtWriter<'a>(&'a mut dyn FmtRef);

impl FmtWriter<'_> {
  #[inline(always)]
  pub(crate) fn write_str(&mut self, s: &str) -> std::fmt::Result {
    self.0.write_str(s)
  }

  #[inline(always)]
  pub(crate) fn write_char(&mut self, c: char) -> std::fmt::Result {
    self.0.write_char(c)
  }

  #[inline(always)]
  pub(crate) fn with_formatter(
    &mut self,
    f: &mut dyn FnMut(&mut std::fmt::Formatter<'_>) -> std::fmt::Result,
  ) -> std::fmt::Result {
    self.0.with_formatter(f)
  }
}

const FORMAT_ERROR_BIT: usize = 1 << (usize::BITS - 1);
const MAX_FORMAT_LEN: usize = !FORMAT_ERROR_BIT;

struct FormatState<'a> {
  fmt: &'a mut dyn FmtRef,
  // top bit tracks whether std::fmt::Error occurred; lower bits store byte length
  len_and_error: usize,
}

impl<'a> FormatState<'a> {
  #[inline(always)]
  fn new(fmt: &'a mut dyn FmtRef) -> Self {
    Self {
      fmt,
      len_and_error: 0,
    }
  }

  #[inline(always)]
  fn len(&self) -> usize {
    self.len_and_error & MAX_FORMAT_LEN
  }

  #[inline(always)]
  fn has_error(&self) -> bool {
    (self.len_and_error & FORMAT_ERROR_BIT) != 0
  }

  #[inline(always)]
  fn add_len_no_err(&mut self, len: usize) {
    debug_assert!(!self.has_error());
    self.len_and_error =
      self.len_and_error.saturating_add(len).min(MAX_FORMAT_LEN);
  }

  #[inline(always)]
  fn add_len(&mut self, len: usize) {
    let err_bit = self.len_and_error & FORMAT_ERROR_BIT;
    let new_len = (self.len_and_error & MAX_FORMAT_LEN)
      .saturating_add(len)
      .min(MAX_FORMAT_LEN);
    self.len_and_error = err_bit | new_len;
  }

  #[cold]
  #[inline(never)]
  fn record_error(&mut self, len: usize) {
    self.len_and_error |= FORMAT_ERROR_BIT;
    self.add_len(len);
  }
}

trait FmtRef {
  fn write_str(&mut self, s: &str) -> std::fmt::Result;
  fn write_char(&mut self, c: char) -> std::fmt::Result;
  fn with_formatter(
    &mut self,
    f: &mut dyn FnMut(&mut std::fmt::Formatter<'_>) -> std::fmt::Result,
  ) -> std::fmt::Result;
}

impl FmtRef for std::fmt::Formatter<'_> {
  #[inline(always)]
  fn write_str(&mut self, s: &str) -> std::fmt::Result {
    std::fmt::Formatter::write_str(self, s)
  }

  #[inline(always)]
  fn write_char(&mut self, c: char) -> std::fmt::Result {
    Write::write_char(self, c)
  }

  #[inline(always)]
  fn with_formatter(
    &mut self,
    f: &mut dyn FnMut(&mut std::fmt::Formatter<'_>) -> std::fmt::Result,
  ) -> std::fmt::Result {
    f(self)
  }
}

#[cold]
#[inline(never)]
fn string_builder_replaced_panic() -> ! {
  panic!("string builder was replaced during build");
}

#[cold]
#[inline(never)]
fn fmt_builder_replaced_panic() -> ! {
  panic!("string builder was replaced during fmt");
}

#[cold]
#[inline(never)]
fn bytes_builder_replaced_panic() -> ! {
  panic!("bytes builder was replaced during build");
}

fn calculate_replace_capacity(value: &str, from: &str, to: &str) -> usize {
  if from.len() == to.len() {
    return value.len();
  }
  let count = if from.len() == 1 {
    let needle = from.as_bytes()[0];
    value.as_bytes().iter().filter(|&&b| b == needle).count()
  } else if from.is_empty() {
    // count UTF-8 char boundaries without decoding code points
    value.bytes().filter(|&b| (b as i8) >= -0x40).count() + 1
  } else {
    value.match_indices(from).count()
  };
  if to.len() > from.len() {
    value
      .len()
      .saturating_add(count.saturating_mul(to.len() - from.len()))
  } else {
    value.len() - count * (from.len() - to.len())
  }
}

fn push_with_replace<TString: StringTypeMut>(
  buffer: &mut TString,
  value: &str,
  from: &str,
  to: &str,
) {
  #[inline(always)]
  fn push_parts<'a, TString: StringTypeMut>(
    buffer: &mut TString,
    mut parts: impl Iterator<Item = &'a str>,
    to: &str,
  ) {
    if let Some(first) = parts.next() {
      if !first.is_empty() {
        buffer.push_str(first);
      }
      if to.is_empty() {
        for part in parts {
          if !part.is_empty() {
            buffer.push_str(part);
          }
        }
      } else {
        for part in parts {
          buffer.push_str(to);
          if !part.is_empty() {
            buffer.push_str(part);
          }
        }
      }
    }
  }

  if from.len() == 1 {
    push_parts(buffer, value.split(from.as_bytes()[0] as char), to);
  } else {
    push_parts(buffer, value.split(from), to);
  }
}

fn format_with_replace(
  formatter: &mut std::fmt::Formatter<'_>,
  value: &str,
  from: &str,
  to: &str,
) -> Result<usize, std::fmt::Error> {
  #[inline(always)]
  fn write_parts<'a>(
    formatter: &mut std::fmt::Formatter<'_>,
    mut parts: impl Iterator<Item = &'a str>,
    to: &str,
  ) -> Result<usize, std::fmt::Error> {
    let mut size = 0usize;
    if let Some(first) = parts.next() {
      if !first.is_empty() {
        formatter.write_str(first)?;
        size = size.saturating_add(first.len());
      }
      if to.is_empty() {
        for part in parts {
          if !part.is_empty() {
            formatter.write_str(part)?;
            size = size.saturating_add(part.len());
          }
        }
      } else {
        for part in parts {
          formatter.write_str(to)?;
          size = size.saturating_add(to.len());
          if !part.is_empty() {
            formatter.write_str(part)?;
            size = size.saturating_add(part.len());
          }
        }
      }
    }
    Ok(size)
  }

  if from.len() == 1 {
    write_parts(formatter, value.split(from.as_bytes()[0] as char), to)
  } else {
    write_parts(formatter, value.split(from), to)
  }
}

#[cfg(test)]
mod test {
  use super::*;

  struct DummyFmtRef;

  impl FmtRef for DummyFmtRef {
    fn write_str(&mut self, _s: &str) -> std::fmt::Result {
      Ok(())
    }

    fn write_char(&mut self, _c: char) -> std::fmt::Result {
      Ok(())
    }

    fn with_formatter(
      &mut self,
      _f: &mut dyn FnMut(&mut std::fmt::Formatter<'_>) -> std::fmt::Result,
    ) -> std::fmt::Result {
      Ok(())
    }
  }

  #[test]
  fn format_state_clamps_without_flipping_error_bit() {
    let mut dummy = DummyFmtRef;
    let mut state = FormatState::new(&mut dummy);
    assert!(!state.has_error());
    assert_eq!(state.len(), 0);

    state.add_len_no_err(MAX_FORMAT_LEN - 5);
    assert!(!state.has_error());
    assert_eq!(state.len(), MAX_FORMAT_LEN - 5);

    state.add_len_no_err(usize::MAX);
    assert!(!state.has_error());
    assert_eq!(state.len(), MAX_FORMAT_LEN);

    state.record_error(10);
    assert!(state.has_error());
    assert_eq!(state.len(), MAX_FORMAT_LEN);

    state.add_len(usize::MAX);
    assert!(state.has_error());
    assert_eq!(state.len(), MAX_FORMAT_LEN);
  }
}
