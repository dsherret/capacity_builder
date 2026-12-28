use hipstr::HipStr;

use crate::BytesAppendableValue;
use crate::BytesTypeMut;
use crate::FmtWriter;
use crate::StringAppendableValue;
use crate::StringType;
use crate::StringTypeMut;

impl StringType for HipStr<'static> {
  type MutType = HipStr<'static>;

  #[inline(always)]
  fn with_capacity(
    size: usize,
  ) -> Result<Self::MutType, std::collections::TryReserveError> {
    Ok(HipStr::with_capacity(size))
  }

  #[inline(always)]
  fn from_mut(inner: Self::MutType) -> Self {
    inner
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

  #[test]
  fn builds() {
    let hipstr = HipStr::from(" Testing");
    let text = StringBuilder::<hipstr::HipStr>::build(|builder| {
      builder.append("Hello");
      builder.append(" there!");
      builder.append(&hipstr);
      builder.append(Some(&hipstr));
    })
    .unwrap();
    assert_eq!(text, "Hello there! Testing Testing");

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
