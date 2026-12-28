use std::borrow::Cow;
use std::collections::TryReserveError;
use std::fmt::Write;
use std::marker::PhantomData;

#[cfg(feature = "ecow")]
pub mod ecow;
#[cfg(feature = "hipstr")]
pub mod hipstr;

pub use capacity_builder_macros::CapacityDisplay;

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

impl StringAppendableValue for &Box<str> {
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
}

impl BytesAppendableValue for &Box<str> {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self.as_bytes());
  }
}

pub trait StringAppendableValue {
  fn byte_len(&self) -> usize;
  fn push_to<TString: StringTypeMut>(&self, text: &mut TString);
  fn write_to_formatter(
    &self,
    fmt: &mut std::fmt::Formatter<'_>,
  ) -> std::fmt::Result;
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

impl BytesAppendableValue for &Box<[u8]> {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self);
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

impl StringAppendableValue for &str {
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
}

impl BytesAppendableValue for &str {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self.as_bytes());
  }
}

impl StringAppendableValue for &String {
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
}

impl BytesAppendableValue for &String {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self.as_bytes());
  }
}

impl StringAppendableValue for &Cow<'_, str> {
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
}

impl BytesAppendableValue for &Cow<'_, str> {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self.as_bytes());
  }
}

impl BytesAppendableValue for &Cow<'_, [u8]> {
  #[inline(always)]
  fn byte_len(&self) -> usize {
    self.len()
  }

  #[inline(always)]
  fn push_to<TBytes: BytesTypeMut>(&self, bytes: &mut TBytes) {
    bytes.extend_from_slice(self);
  }
}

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
    fmt.write_char(*self)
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
  Capacity,
  Text(TStringMut),
  Format(&'a mut dyn FmtRef),
  FormatError(std::fmt::Error),
}

pub struct StringBuilder<'a, TString: StringType = String> {
  capacity: usize,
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
      mode: Mode::Format(fmt),
      capacity: 0,
    };
    build(&mut state);
    match state.mode {
      Mode::Format(_) => Ok(()),
      Mode::FormatError(error) => Err(error),
      Mode::Capacity | Mode::Text(_) => fmt_builder_replaced_panic(),
    }
  }
}

impl<'a, TString: StringType> StringBuilder<'a, TString> {
  #[inline(always)]
  pub fn build(
    build: impl Fn(&mut StringBuilder<'a, TString>),
  ) -> Result<TString, TryReserveError> {
    let mut state = StringBuilder {
      mode: Mode::Capacity,
      capacity: 0,
    };
    build(&mut state);
    if !matches!(state.mode, Mode::Capacity) {
      string_builder_replaced_panic();
    }
    let text = TString::with_capacity(state.capacity)?;
    state.mode = Mode::Text(text);
    build(&mut state);
    let Mode::Text(text) = state.mode else {
      string_builder_replaced_panic();
    };
    debug_assert_eq!(state.capacity, text.len());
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
      Mode::Capacity | Mode::Format(_) | Mode::FormatError(_) => self.capacity,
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

  pub fn append_with_replace(&mut self, value: &'a str, from: &str, to: &str) {
    if from == to {
      self.append(value);
      return;
    }

    match &mut self.mode {
      Mode::Text(buffer) => {
        let mut last_end = 0;
        for (start, part) in value.match_indices(from) {
          buffer.push_str(&value[last_end..start]);
          buffer.push_str(to);
          last_end = start + part.len();
        }
        buffer.push_str(&value[last_end..]);
      }
      Mode::Format(formatter) => {
        let mut size = 0;
        let result = formatter.with_formatter(&mut |fmt| {
          size = format_with_replace(fmt, value, from, to)?;
          Ok(())
        });
        match result {
          Ok(()) => self.capacity = self.capacity.saturating_add(size),
          Err(e) => {
            // this is very rare, so if it happens we transition
            // to an error state, storing the error to be surfaced
            // later and don't bother formatting the remaining bytes
            self.mode = Mode::FormatError(e);
            self.capacity = self
              .capacity
              .saturating_add(calculate_capacity(value, from, to));
          }
        }
      }
      Mode::Capacity | Mode::FormatError(_) => {
        self.capacity = self
          .capacity
          .saturating_add(calculate_capacity(value, from, to));
      }
    }

    fn calculate_capacity(value: &str, from: &str, to: &str) -> usize {
      if from.len() == to.len() {
        value.len()
      } else {
        let count = value.match_indices(from).count();
        if to.len() > from.len() {
          value
            .len()
            .saturating_add(count.saturating_mul(to.len() - from.len()))
        } else {
          value.len() - count * (from.len() - to.len())
        }
      }
    }

    fn format_with_replace(
      formatter: &mut std::fmt::Formatter<'_>,
      value: &str,
      from: &str,
      to: &str,
    ) -> Result<usize, std::fmt::Error> {
      let mut last_end = 0;
      let mut size = 0;
      for (start, part) in value.match_indices(from) {
        let before = &value[last_end..start];
        formatter.write_str(before)?;
        formatter.write_str(to)?;
        size += before.len() + to.len();
        last_end = start + part.len();
      }
      let remaining = &value[last_end..];
      formatter.write_str(remaining)?;
      size += remaining.len();
      Ok(size)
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
      Mode::Capacity => self.capacity += size,
      Mode::Format(formatter) => {
        let text = build();
        let text = text.as_ref();
        debug_assert_eq!(
          text.len(),
          size,
          "append_owned_unsafe used where size was not equal!"
        );
        if let Err(e) = formatter.write_str(text) {
          // this is very rare, so if it happens we transition
          // to an error state, storing the error to be surfaced
          // later and don't bother formatting the remaining bytes
          self.mode = Mode::FormatError(e);
        }
        self.capacity += size;
      }
      Mode::FormatError(_) => {
        // keep setting the capacity in case the remaining
        // code relies on this
        self.capacity += size;
      }
    }
  }

  #[inline(always)]
  fn append_value(&mut self, value: impl StringAppendableValue) {
    match &mut self.mode {
      Mode::Text(t) => value.push_to(t),
      Mode::Capacity => self.capacity += value.byte_len(),
      Mode::Format(formatter) => {
        let result =
          formatter.with_formatter(&mut |fmt| value.write_to_formatter(fmt));
        if let Err(e) = result {
          // this is very rare, so if it happens we transition
          // to an error state, storing the error to be surfaced
          // later and don't bother formatting the remaining bytes
          self.mode = Mode::FormatError(e);
        }
        self.capacity += value.byte_len();
      }
      Mode::FormatError(_) => {
        // keep setting the capacity in case the remaining
        // code relies on this
        self.capacity += value.byte_len();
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

trait FmtRef {
  fn write_str(&mut self, s: &str) -> std::fmt::Result;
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
