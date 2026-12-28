use capacity_builder::BytesAppendable;
use capacity_builder::BytesBuilder;
use capacity_builder::BytesType;
use capacity_builder::CapacityDisplay;
use capacity_builder::StringAppendable;
use capacity_builder::StringAppendableValue;
use capacity_builder::StringBuilder;
use capacity_builder::StringType;
use capacity_builder::StringTypeMut;

#[derive(CapacityDisplay)]
struct MyStruct;

impl<'a> StringAppendable<'a> for &'a MyStruct {
  fn append_to_builder<TString: StringType>(
    self,
    builder: &mut StringBuilder<'a, TString>,
  ) {
    builder.append("Hello");
    builder.append(" there!");
  }
}

#[test]
fn bytes_builder_be_and_le() {
  let bytes = BytesBuilder::<Vec<u8>>::build(|builder| {
    builder.append_be(6i32);
    builder.append_le(8i32);
  })
  .unwrap();
  assert_eq!(bytes, vec![0, 0, 0, 6, 8, 0, 0, 0]);
}

#[test]
fn bytes_builder() {
  const CONST_BYTES: &[u8; 7] = b"Hello, ";
  let bytes = BytesBuilder::build(|builder| {
    builder.append(CONST_BYTES);
    assert_eq!(builder.len(), 7);
    builder.append("world!");
    assert_eq!(builder.len(), 13);
    builder.append("testing ");
    assert_eq!(builder.len(), 21);
    builder.append('a');
    builder.append('\0');
    builder.append('\x7f');
    builder.append('\u{80}');
    builder.append('é');
    builder.append('中');
    builder.append('🦀');
  })
  .unwrap();
  assert_eq!(
    String::from_utf8(bytes).unwrap(),
    "Hello, world!testing a\0\x7f\u{80}é中🦀"
  );
}

#[test]
fn formatter() {
  struct CustomValue(&'static str);

  impl StringAppendableValue for CustomValue {
    fn byte_len(&self) -> usize {
      self.0.len()
    }

    fn push_to<TString: StringTypeMut>(&self, text: &mut TString) {
      text.push_str(self.0);
    }

    fn write_to_formatter(
      &self,
      fmt: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
      fmt.write_str(self.0)
    }
  }

  struct MyStruct;

  impl std::fmt::Display for MyStruct {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      StringBuilder::fmt(f, |builder| {
        builder.append("Hello there!");
        builder.append(' ');
        builder.append('🦀');
        builder.append(-42i32);
        builder.append(None::<&str>);
        builder.append(Some("!"));
        builder.append(CustomValue("custom"));
        builder.append(Some(CustomValue("+")));
        builder.append(None::<CustomValue>);
        assert_eq!(builder.len(), "Hello there! 🦀-42!custom+".len());
      })
    }
  }

  assert_eq!(format!("{}", MyStruct), "Hello there! 🦀-42!custom+");
  assert!(
    std::mem::size_of::<StringBuilder<'_, String>>()
      <= 4 * std::mem::size_of::<usize>()
  );
}

#[test]
fn formatter_error() {
  struct AppendableError;

  impl StringAppendableValue for AppendableError {
    fn byte_len(&self) -> usize {
      1
    }

    fn push_to<TString: StringTypeMut>(&self, _text: &mut TString) {
      unreachable!();
    }

    fn write_to_formatter(
      &self,
      _fmt: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
      std::fmt::Result::Err(std::fmt::Error)
    }
  }

  struct MyStruct;

  impl std::fmt::Display for MyStruct {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      let result = StringBuilder::fmt(f, |builder| {
        builder.append("Will show");
        builder.append(AppendableError);
        builder.append("This won't");
      });
      assert!(result.is_err());

      Ok(())
    }
  }

  assert_eq!(format!("{}", MyStruct), "Will show");
}

#[test]
fn string_append_integers() {
  fn assert_int<T>(value: T)
  where
    T: StringAppendableValue + std::fmt::Display + Copy + 'static,
  {
    let expected = value.to_string();
    assert_eq!(value.byte_len(), expected.len());

    let built = StringBuilder::<String>::build(|builder| {
      builder.append(value);
      assert_eq!(builder.len(), expected.len());
    })
    .unwrap();
    assert_eq!(built, expected);
    assert_eq!(built.capacity(), expected.len());

    struct Wrapper<T>(T);
    impl<T: StringAppendableValue + Copy + 'static> std::fmt::Display
      for Wrapper<T>
    {
      fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        StringBuilder::fmt(f, |builder| {
          builder.append(self.0);
        })
      }
    }
    assert_eq!(format!("{}", Wrapper(value)), expected);
  }

  for v in i8::MIN..=i8::MAX {
    assert_int(v);
  }
  for v in [
    i16::MIN,
    -1000,
    -998,
    -10,
    -1,
    0,
    1,
    10,
    98,
    998,
    1000,
    i16::MAX,
  ] {
    assert_int(v);
  }
  for v in [i32::MIN, -1_000_000, -10, -1, 0, 1, 10, 1_000_000, i32::MAX] {
    assert_int(v);
  }
  for v in [
    i64::MIN,
    -10i64.pow(18),
    -(10i64.pow(18) - 1),
    -10,
    -1,
    0,
    1,
    10,
    10i64.pow(18) - 1,
    10i64.pow(18),
    i64::MAX,
  ] {
    assert_int(v);
  }
  for v in [
    i128::MIN,
    -10i128.pow(38),
    -(10i128.pow(38) - 1),
    -(u64::MAX as i128) - 1,
    -(u64::MAX as i128),
    -10,
    -1,
    0,
    1,
    10,
    u64::MAX as i128,
    (u64::MAX as i128) + 1,
    10i128.pow(38) - 1,
    10i128.pow(38),
    i128::MAX,
  ] {
    assert_int(v);
  }
  for v in [isize::MIN, -10, -1, 0, 1, 10, isize::MAX] {
    assert_int(v);
  }
  for v in u8::MIN..=u8::MAX {
    assert_int(v);
  }
  for v in [0u16, 1, 9, 10, 999, 1000, u16::MAX] {
    assert_int(v);
  }
  for v in [0u32, 1, 9, 10, u32::MAX] {
    assert_int(v);
  }
  for v in [
    0u64,
    1,
    9,
    10,
    98,
    10u64.pow(19) - 2,
    10u64.pow(19) - 1,
    10u64.pow(19),
    u64::MAX,
  ] {
    assert_int(v);
  }
  for v in [
    0u128,
    1,
    9,
    10,
    u64::MAX as u128,
    (u64::MAX as u128) + 1,
    10u128.pow(38) - 1,
    10u128.pow(38),
    u128::MAX,
  ] {
    assert_int(v);
  }
  for v in [0usize, 1, 9, 10, usize::MAX] {
    assert_int(v);
  }
}

#[test]
fn string_append_owned() {
  let text = StringBuilder::<String>::build(|builder| {
    builder.append_owned_unsafe(10, || "0123456789".to_string());
  })
  .unwrap();
  assert_eq!(text, "0123456789");

  struct DisplayOwned;
  impl std::fmt::Display for DisplayOwned {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      StringBuilder::fmt(f, |builder| {
        builder.append_owned_unsafe(10, || "0123456789".to_string());
      })
    }
  }
  assert_eq!(format!("{}", DisplayOwned), "0123456789");

  struct FailWriter;
  impl std::fmt::Write for FailWriter {
    fn write_str(&mut self, _s: &str) -> std::fmt::Result {
      Err(std::fmt::Error)
    }
  }

  struct DisplayOwnedErr;
  impl std::fmt::Display for DisplayOwnedErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      let mut second_called = false;
      let result = StringBuilder::fmt(f, |builder| {
        builder.append_owned_unsafe(4, || "abcd".to_string());
        assert_eq!(builder.len(), 4);
        builder.append_owned_unsafe(3, || {
          second_called = true;
          "efg".to_string()
        });
        assert_eq!(builder.len(), 7);
      });
      assert!(result.is_err());
      assert!(!second_called);
      result
    }
  }
  assert!(std::fmt::write(
    &mut FailWriter,
    format_args!("{}", DisplayOwnedErr)
  )
  .is_err());
}

#[test]
fn swapped_string_builders_are_memory_safe() {
  let appended_after_swap = std::cell::Cell::new(false);
  let outer_err =
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
      let _ = StringBuilder::<'static, String>::build(|b1| {
        let cell = std::cell::RefCell::new(b1);
        let inner_err =
          std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = StringBuilder::<'static, String>::build(|b2| {
              std::mem::swap(*cell.borrow_mut(), b2);
            });
          }))
          .unwrap_err();
        assert_eq!(
          inner_err.downcast_ref::<&str>().copied(),
          Some("string builder was replaced during build"),
        );
        cell.borrow_mut().append("safe");
        appended_after_swap.set(true);
      });
    }))
    .unwrap_err();
  assert!(appended_after_swap.get());
  assert_eq!(
    outer_err.downcast_ref::<&str>().copied(),
    Some("string builder was replaced during build"),
  );
}

#[test]
fn swapped_bytes_builders_are_memory_safe() {
  let appended_after_swap = std::cell::Cell::new(false);
  let outer_err =
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
      let _ = BytesBuilder::<'static, Vec<u8>>::build(|b1| {
        let cell = std::cell::RefCell::new(b1);
        let inner_err =
          std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = BytesBuilder::<'static, Vec<u8>>::build(|b2| {
              std::mem::swap(*cell.borrow_mut(), b2);
            });
          }))
          .unwrap_err();
        assert_eq!(
          inner_err.downcast_ref::<&str>().copied(),
          Some("bytes builder was replaced during build"),
        );
        cell.borrow_mut().append("safe");
        appended_after_swap.set(true);
      });
    }))
    .unwrap_err();
  assert!(appended_after_swap.get());
  assert_eq!(
    outer_err.downcast_ref::<&str>().copied(),
    Some("bytes builder was replaced during build"),
  );
}

#[test]
fn swapped_fmt_builder_panics_safely() {
  struct SwapFmt;
  impl std::fmt::Display for SwapFmt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      let err = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = StringBuilder::fmt(f, |b1| {
          let cell = std::cell::RefCell::new(b1);
          let _ =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
              let _ = StringBuilder::build(|b2| {
                std::mem::swap(*cell.borrow_mut(), b2);
              });
            }));
        });
      }))
      .unwrap_err();
      assert_eq!(
        err.downcast_ref::<&str>().copied(),
        Some("string builder was replaced during fmt"),
      );
      Ok(())
    }
  }
  assert_eq!(format!("{}", SwapFmt), "");
}

#[test]
fn formatter_with_borrowed_struct() {
  struct Borrowed<'a>(&'a str);

  impl<'a> StringAppendable<'a> for &'a Borrowed<'a> {
    fn append_to_builder<TString: StringType>(
      self,
      builder: &mut StringBuilder<'a, TString>,
    ) {
      builder.append(self.0);
    }
  }

  impl std::fmt::Display for Borrowed<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      StringBuilder::fmt(f, |builder| {
        builder.append(self);
      })
    }
  }

  let owned = String::from("borrowed text");
  let val = Borrowed(&owned);
  assert_eq!(format!("{}", val), "borrowed text");

  struct ExplicitStaticFmt;
  impl std::fmt::Display for ExplicitStaticFmt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      StringBuilder::<'static, String>::fmt(f, |builder| {
        builder.append("static");
      })
    }
  }
  assert_eq!(format!("{}", ExplicitStaticFmt), "static");
}

#[test]
fn string_append_with_replace() {
  let cases = [
    // same length
    ("", "/", "+", ""),
    ("package/test", "/", "+", "package+test"),
    ("package/test/", "/", "+", "package+test+"),
    ("/package/test/", "/", "+", "+package+test+"),
    ("////", "/", "+", "++++"),
    ("/", "/", "+", "+"),
    ("same", "same", "same", "same"),
    ("🦀/🦀", "🦀", "abcd", "abcd/abcd"),
    // from greater than to
    ("package/test", "package", "test", "test/test"),
    ("package/package", "package", "p", "p/p"),
    ("a/b/c", "/", "", "abc"),
    ("aaa", "a", "", ""),
    ("a", "longer_than_input", "", "a"),
    ("hello", "xyz", "", "hello"),
    ("aaa", "aa", "b", "ba"),
    ("🦀/🦀", "🦀", "!", "!/!"),
    // to greater than from
    ("package/test", "test", "package", "package/package"),
    ("a/b/c", "/", "::", "a::b::c"),
    ("hello", "xyz", "longer", "hello"),
    ("aaa", "aa", "bbb", "bbba"),
    ("🦀/🦀", "/", "🎉", "🦀🎉🦀"),
    ("é/é", "é", "🎉", "🎉/🎉"),
    // empty from
    ("", "", "", ""),
    ("ab", "", "", "ab"),
    ("", "", "-", "-"),
    ("ab", "", "-", "-a-b-"),
    ("🦀a", "", "-", "-🦀-a-"),
  ];
  for (input, from, to, output) in cases {
    assert_eq!(input.replace(from, to), output);

    let expected = format!("testing{}testing", output);
    let text = StringBuilder::<String>::build(|builder| {
      builder.append("testing");
      builder.append_with_replace(input, from, to);
      assert_eq!(builder.len(), "testing".len() + output.len());
      builder.append("testing");
    })
    .unwrap();
    assert_eq!(text, expected);

    struct DisplayReplace<'a>(&'a str, &'a str, &'a str);
    impl std::fmt::Display for DisplayReplace<'_> {
      fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        StringBuilder::fmt(f, |builder| {
          builder.append("testing");
          builder.append_with_replace(self.0, self.1, self.2);
          assert_eq!(
            builder.len(),
            "testing".len() + self.0.replace(self.1, self.2).len()
          );
          builder.append("testing");
        })
      }
    }
    assert_eq!(format!("{}", DisplayReplace(input, from, to)), expected);
  }
}

#[test]
fn string_append_with_replace_format_error_preserves_len() {
  struct LimitedWriter {
    remaining: usize,
  }

  impl std::fmt::Write for LimitedWriter {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
      if s.len() > self.remaining {
        return Err(std::fmt::Error);
      }
      self.remaining -= s.len();
      Ok(())
    }
  }

  struct TestDisplay;
  impl std::fmt::Display for TestDisplay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      let result = StringBuilder::fmt(f, |builder| {
        builder.append("prefix:");
        assert_eq!(builder.len(), 7);
        builder.append_with_replace("a/b/c", "/", "::");
        assert_eq!(builder.len(), 7 + "a::b::c".len());
        builder.append_with_replace("x/y", "/", "-->");
        assert_eq!(builder.len(), 7 + "a::b::c".len() + "x-->y".len());
        builder.append("!");
        assert_eq!(builder.len(), 7 + "a::b::c".len() + "x-->y".len() + 1);
      });
      assert!(result.is_err());
      result
    }
  }

  let mut writer = LimitedWriter { remaining: 8 };
  assert!(
    std::fmt::write(&mut writer, format_args!("{}", TestDisplay)).is_err()
  );
}

#[test]
fn string_buildable() {
  let text = StringBuilder::<String>::build(|builder| {
    builder.append(&MyStruct);
  })
  .unwrap();
  assert_eq!(text, "Hello there!");
  assert_eq!(format!("{}", MyStruct), "Hello there!");
  assert_eq!(MyStruct.to_string(), "Hello there!");
}

#[test]
fn capacity_display_generics_and_hygiene() {
  #[derive(CapacityDisplay)]
  pub struct BorrowedDisplay<'a>(&'a str);

  impl<'a> StringAppendable<'a> for &'a BorrowedDisplay<'a> {
    fn append_to_builder<TString: StringType>(
      self,
      builder: &mut StringBuilder<'a, TString>,
    ) {
      builder.append(self.0);
    }
  }

  #[derive(CapacityDisplay)]
  struct GenericDisplay<T>(T);

  impl<'a, T> StringAppendable<'a> for &'a GenericDisplay<T>
  where
    &'a T: StringAppendable<'a>,
  {
    fn append_to_builder<TString: StringType>(
      self,
      builder: &mut StringBuilder<'a, TString>,
    ) {
      builder.append(&self.0);
    }
  }

  #[derive(CapacityDisplay)]
  struct BoundedGenericDisplay<T: AsRef<str>>(T);

  impl<'a, T: AsRef<str>> StringAppendable<'a> for &'a BoundedGenericDisplay<T> {
    fn append_to_builder<TString: StringType>(
      self,
      builder: &mut StringBuilder<'a, TString>,
    ) {
      builder.append(self.0.as_ref());
    }
  }

  #[derive(CapacityDisplay)]
  struct CollidingParamName<TString>(TString);

  impl<'a, TString> StringAppendable<'a> for &'a CollidingParamName<TString>
  where
    &'a TString: StringAppendable<'a>,
  {
    fn append_to_builder<T: StringType>(
      self,
      builder: &mut StringBuilder<'a, T>,
    ) {
      builder.append(&self.0);
    }
  }

  #[derive(CapacityDisplay)]
  struct ConstGenericDisplay<const N: usize>([char; N]);

  impl<'a, const N: usize> StringAppendable<'a> for &'a ConstGenericDisplay<N> {
    fn append_to_builder<TString: StringType>(
      self,
      builder: &mut StringBuilder<'a, TString>,
    ) {
      for &c in &self.0 {
        builder.append(c);
      }
    }
  }

  #[derive(CapacityDisplay)]
  enum EnumDisplay {
    First,
    Second,
  }

  impl<'a> StringAppendable<'a> for &'a EnumDisplay {
    fn append_to_builder<TString: StringType>(
      self,
      builder: &mut StringBuilder<'a, TString>,
    ) {
      match self {
        EnumDisplay::First => builder.append("first"),
        EnumDisplay::Second => builder.append("second"),
      }
    }
  }

  mod shadowed {
    #[allow(dead_code)]
    struct String;
    #[allow(dead_code)]
    mod std {}

    #[derive(crate::CapacityDisplay)]
    pub struct Shadowed;

    impl<'a> ::capacity_builder::StringAppendable<'a> for &'a Shadowed {
      fn append_to_builder<TString: ::capacity_builder::StringType>(
        self,
        builder: &mut ::capacity_builder::StringBuilder<'a, TString>,
      ) {
        builder.append("shadowed");
      }
    }
  }

  let owned = "hello".to_string();
  let borrowed = BorrowedDisplay(&owned);
  assert_eq!(borrowed.to_string(), "hello");
  assert_eq!(format!("{}", borrowed), "hello");
  assert_eq!(borrowed.to_custom_string::<Box<str>>().as_ref(), "hello");

  let generic = GenericDisplay("world".to_string());
  assert_eq!(generic.to_string(), "world");
  assert_eq!(format!("{}", generic), "world");

  fn call_bounded<T: AsRef<str>>(val: &BoundedGenericDisplay<T>) -> String {
    val.to_string()
  }
  let bounded = BoundedGenericDisplay("bounded");
  assert_eq!(call_bounded(&bounded), "bounded");
  assert_eq!(format!("{}", bounded), "bounded");

  let colliding = CollidingParamName("collide".to_string());
  assert_eq!(colliding.to_string(), "collide");
  assert_eq!(colliding.to_custom_string::<Box<str>>().as_ref(), "collide");
  assert_eq!(format!("{}", colliding), "collide");

  let const_gen = ConstGenericDisplay(['a', 'b', 'c']);
  assert_eq!(const_gen.to_string(), "abc");
  assert_eq!(format!("{}", const_gen), "abc");

  assert_eq!(EnumDisplay::First.to_string(), "first");
  assert_eq!(format!("{}", EnumDisplay::Second), "second");

  #[derive(CapacityDisplay)]
  struct WithWhere<'a, T>(&'a str, T)
  where
    T: Clone;

  impl<'a, T> StringAppendable<'a> for &'a WithWhere<'_, T>
  where
    T: Clone,
    &'a T: StringAppendable<'a>,
  {
    fn append_to_builder<TString: StringType>(
      self,
      builder: &mut StringBuilder<'a, TString>,
    ) {
      builder.append(self.0);
      builder.append(':');
      builder.append(&self.1);
    }
  }

  let local_key = "k".to_string();
  let with_where = WithWhere(&local_key, "v".to_string());
  assert_eq!(with_where.to_string(), "k:v");
  assert_eq!(with_where.to_custom_string::<Box<str>>().as_ref(), "k:v");
  assert_eq!(format!("{}", with_where), "k:v");

  #[derive(CapacityDisplay)]
  struct MultiCollide<TString, __TString>(TString, __TString);

  impl<'a, A, B> StringAppendable<'a> for &'a MultiCollide<A, B>
  where
    &'a A: StringAppendable<'a>,
    &'a B: StringAppendable<'a>,
  {
    fn append_to_builder<T: StringType>(
      self,
      builder: &mut StringBuilder<'a, T>,
    ) {
      builder.append(&self.0);
      builder.append(&self.1);
    }
  }

  let multi = MultiCollide("a".to_string(), "b".to_string());
  assert_eq!(multi.to_custom_string::<Box<str>>().as_ref(), "ab");

  #[derive(CapacityDisplay)]
  #[allow(non_camel_case_types)]
  struct RawCollide<r#TString>(r#TString);

  impl<'a, T> StringAppendable<'a> for &'a RawCollide<T>
  where
    &'a T: StringAppendable<'a>,
  {
    fn append_to_builder<S: StringType>(
      self,
      builder: &mut StringBuilder<'a, S>,
    ) {
      builder.append(&self.0);
    }
  }

  let raw = RawCollide("raw".to_string());
  assert_eq!(raw.to_custom_string::<Box<str>>().as_ref(), "raw");

  #[derive(CapacityDisplay)]
  struct CollidingLifetime<'__cb, T>(&'__cb str, T);

  impl<'a, T> StringAppendable<'a> for &'a CollidingLifetime<'_, T>
  where
    &'a T: StringAppendable<'a>,
  {
    fn append_to_builder<S: StringType>(
      self,
      builder: &mut StringBuilder<'a, S>,
    ) {
      builder.append(self.0);
      builder.append(&self.1);
    }
  }

  let lt = CollidingLifetime(&local_key, "1".to_string());
  assert_eq!(lt.to_string(), "k1");

  #[allow(non_upper_case_globals)]
  {
    #[derive(CapacityDisplay)]
    struct ConstCollide<const TString: usize>([char; TString]);

    impl<'a, const N: usize> StringAppendable<'a> for &'a ConstCollide<N> {
      fn append_to_builder<S: StringType>(
        self,
        builder: &mut StringBuilder<'a, S>,
      ) {
        for &c in &self.0 {
          builder.append(c);
        }
      }
    }

    assert_eq!(
      ConstCollide(['x', 'y'])
        .to_custom_string::<Box<str>>()
        .as_ref(),
      "xy"
    );
  }

  #[derive(CapacityDisplay)]
  struct ConditionalConst<const N: usize>([char; N]);

  impl<'a> StringAppendable<'a> for &'a ConditionalConst<2> {
    fn append_to_builder<S: StringType>(
      self,
      builder: &mut StringBuilder<'a, S>,
    ) {
      builder.append(self.0[0]);
      builder.append(self.0[1]);
    }
  }

  assert_eq!(ConditionalConst(['o', 'k']).to_string(), "ok");

  #[derive(CapacityDisplay)]
  struct DefaultGeneric<T = String>(T)
  where
    T: AsRef<str>;

  impl<'a, T: AsRef<str>> StringAppendable<'a> for &'a DefaultGeneric<T> {
    fn append_to_builder<S: StringType>(
      self,
      builder: &mut StringBuilder<'a, S>,
    ) {
      builder.append(self.0.as_ref());
    }
  }

  let def: DefaultGeneric = DefaultGeneric("def".to_string());
  assert_eq!(def.to_string(), "def");

  #[derive(CapacityDisplay)]
  struct UnsizedDisplay<T: ?Sized>(T);

  impl<'a> StringAppendable<'a> for &'a UnsizedDisplay<[char]> {
    fn append_to_builder<S: StringType>(
      self,
      builder: &mut StringBuilder<'a, S>,
    ) {
      for &c in &self.0 {
        builder.append(c);
      }
    }
  }

  let unsized_val: &UnsizedDisplay<[char]> = &UnsizedDisplay(['d', 's', 't']);
  assert_eq!(unsized_val.to_string(), "dst");
  assert_eq!(format!("{}", unsized_val), "dst");

  #[deprecated]
  #[derive(CapacityDisplay)]
  struct DeprecatedDisplay;

  #[allow(deprecated)]
  impl<'a> StringAppendable<'a> for &'a DeprecatedDisplay {
    fn append_to_builder<S: StringType>(
      self,
      builder: &mut StringBuilder<'a, S>,
    ) {
      builder.append("old");
    }
  }

  #[allow(deprecated)]
  {
    assert_eq!(DeprecatedDisplay.to_string(), "old");
    assert_eq!(format!("{}", DeprecatedDisplay), "old");
  }

  assert_eq!(shadowed::Shadowed.to_string(), "shadowed");
  assert_eq!(
    shadowed::Shadowed.to_custom_string::<Box<str>>().as_ref(),
    "shadowed"
  );
  assert_eq!(format!("{}", shadowed::Shadowed), "shadowed");
}

#[test]
fn bytes_appendable() {
  struct MyStruct;

  impl<'a> BytesAppendable<'a> for &'a MyStruct {
    fn append_to_builder<TBytes: BytesType>(
      self,
      builder: &mut BytesBuilder<'a, TBytes>,
    ) {
      builder.append("Hello");
      builder.append(" there!");
    }
  }

  let bytes = BytesBuilder::<Vec<u8>>::build(|builder| {
    builder.append(&MyStruct);
  })
  .unwrap();
  assert_eq!(bytes, b"Hello there!");
}

#[test]
fn box_str() {
  let boxed_str = " there".to_string().into_boxed_str();
  let text = StringBuilder::<Box<str>>::build(|builder| {
    assert!(builder.is_empty());
    builder.append("");
    builder.append(None::<&str>);
    assert!(builder.is_empty());
    builder.append("hi");
    assert!(!builder.is_empty());
    builder.append(&boxed_str);
    builder.append(Some(&boxed_str));
  })
  .unwrap();
  assert_eq!(text, "hi there there".to_string().into_boxed_str());

  #[allow(clippy::borrowed_box)]
  struct DisplayBoxStr<'a>(&'a Box<str>);
  impl std::fmt::Display for DisplayBoxStr<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      StringBuilder::fmt(f, |builder| {
        assert!(builder.is_empty());
        builder.append("");
        assert!(builder.is_empty());
        builder.append(self.0);
        assert!(!builder.is_empty());
        builder.append(Some(self.0));
      })
    }
  }
  assert_eq!(format!("{}", DisplayBoxStr(&boxed_str)), " there there");

  let bytes = BytesBuilder::<Vec<u8>>::build(|builder| {
    builder.append(&boxed_str);
    builder.append(Some(&boxed_str));
  })
  .unwrap();
  assert_eq!(bytes, b" there there");
}

#[test]
fn box_slice() {
  let box_slice = " there".as_bytes().to_vec().into_boxed_slice();
  let bytes: Box<[u8]> = BytesBuilder::build(|builder| {
    assert!(builder.is_empty());
    builder.append(b"");
    builder.append(None::<&[u8]>);
    assert!(builder.is_empty());
    builder.append("hi");
    assert!(!builder.is_empty());
    builder.append(&box_slice);
    builder.append(Some(&box_slice));
  })
  .unwrap();
  assert_eq!(
    bytes,
    "hi there there".as_bytes().to_vec().into_boxed_slice()
  );
}

#[test]
#[allow(clippy::ptr_arg)]
fn cow_distinct_lifetimes_and_bytes() {
  use std::borrow::Cow;

  fn append_cow_str<'a, 'b>(
    builder: &mut StringBuilder<'a>,
    cow: &'a Cow<'b, str>,
  ) {
    builder.append(cow);
    builder.append(Some(cow));
  }

  fn append_cow_bytes<'a, 'b>(
    builder: &mut BytesBuilder<'a>,
    cow_str: &'a Cow<'b, str>,
    cow_bytes: &'a Cow<'b, [u8]>,
  ) {
    builder.append(cow_str);
    builder.append(cow_bytes);
    builder.append(Some(cow_bytes));
  }

  let cow_borrowed_str: Cow<'static, str> = Cow::Borrowed("hi");
  let cow_owned_str: Cow<'static, str> = Cow::Owned("yo".to_string());
  let cow_borrowed_bytes: Cow<'static, [u8]> = Cow::Borrowed(b"!");
  let cow_owned_bytes: Cow<'static, [u8]> = Cow::Owned(b"?".to_vec());

  let text = StringBuilder::<String>::build(|builder| {
    append_cow_str(builder, &cow_borrowed_str);
    append_cow_str(builder, &cow_owned_str);
  })
  .unwrap();
  assert_eq!(text, "hihiyoyo");

  struct DisplayCow<'a, 'b>(&'a Cow<'b, str>);
  impl std::fmt::Display for DisplayCow<'_, '_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      StringBuilder::fmt(f, |builder| {
        append_cow_str(builder, self.0);
      })
    }
  }
  assert_eq!(format!("{}", DisplayCow(&cow_borrowed_str)), "hihi");
  assert_eq!(format!("{}", DisplayCow(&cow_owned_str)), "yoyo");

  let bytes = BytesBuilder::<Vec<u8>>::build(|builder| {
    append_cow_bytes(builder, &cow_borrowed_str, &cow_borrowed_bytes);
    append_cow_bytes(builder, &cow_owned_str, &cow_owned_bytes);
  })
  .unwrap();
  assert_eq!(bytes, b"hi!!yo??");

  struct FailWriter;
  impl std::fmt::Write for FailWriter {
    fn write_str(&mut self, _s: &str) -> std::fmt::Result {
      Err(std::fmt::Error)
    }
  }

  struct FormatErrorEmpty;
  impl std::fmt::Display for FormatErrorEmpty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
      let result = StringBuilder::fmt(f, |builder| {
        assert!(builder.is_empty());
        builder.append("");
        assert!(builder.is_empty());
        builder.append("x");
        assert!(!builder.is_empty());
      });
      assert!(result.is_err());
      result
    }
  }
  assert!(std::fmt::write(
    &mut FailWriter,
    format_args!("{}", FormatErrorEmpty)
  )
  .is_err());
}

#[test]
fn rc_arc_and_cow_builders() {
  use std::borrow::Cow;
  use std::rc::Rc;
  use std::sync::Arc;

  let rc_str: Rc<str> = StringBuilder::build(|b| b.append("rc")).unwrap();
  let arc_str: Arc<str> = StringBuilder::build(|b| b.append("arc")).unwrap();
  let cow_str: Cow<'_, str> = StringBuilder::build(|b| {
    b.append(&rc_str);
    b.append(':');
    b.append(&arc_str);
  })
  .unwrap();
  assert_eq!(cow_str, "rc:arc");

  let rc_bytes: Rc<[u8]> = BytesBuilder::build(|b| b.append(&rc_str)).unwrap();
  let arc_bytes: Arc<[u8]> =
    BytesBuilder::build(|b| b.append(&arc_str)).unwrap();
  let cow_bytes: Cow<'_, [u8]> = BytesBuilder::build(|b| {
    b.append(&rc_bytes);
    b.append(b':');
    b.append(&arc_bytes);
  })
  .unwrap();
  assert_eq!(cow_bytes.as_ref(), b"rc:arc");

  let to_bytes: Vec<u8> = capacity_builder::appendable_to_bytes(&cow_bytes);
  assert_eq!(to_bytes, b"rc:arc");
}

#[cfg(feature = "ecow")]
#[test]
fn to_string_helpers_ecow() {
  let text: ecow::EcoString = MyStruct.to_custom_string();
  assert_eq!(text, "Hello there!");
  let text: ecow::EcoString = capacity_builder::appendable_to_string(&MyStruct);
  assert_eq!(text, "Hello there!");
  let bytes: ecow::EcoBytes = capacity_builder::appendable_to_bytes("hello");
  assert_eq!(bytes.as_slice(), b"hello");
  let vec: ecow::EcoVec<u8> = capacity_builder::appendable_to_bytes("hello");
  assert_eq!(vec.as_slice(), b"hello");
}

#[cfg(feature = "hipstr")]
#[test]
fn to_string_helpers_hipstr() {
  fn build_for_lifetime<'a>(_anchor: &'a str) -> hipstr::HipStr<'a> {
    MyStruct.to_custom_string()
  }

  let local = String::from("anchor");
  let text: hipstr::HipStr<'_> = build_for_lifetime(&local);
  assert_eq!(text, "Hello there!");
  let text: hipstr::HipStr<'static> =
    capacity_builder::appendable_to_string(&MyStruct);
  assert_eq!(text, "Hello there!");
  let local_text: hipstr::LocalHipStr<'_> = MyStruct.to_custom_string();
  assert_eq!(local_text, "Hello there!");
  let small_text: hipstr::SmallStr<'_> = MyStruct.to_custom_string();
  assert_eq!(small_text, "Hello there!");
  let tiny_text: hipstr::TinyStr = MyStruct.to_custom_string();
  assert_eq!(tiny_text, "Hello there!");
  let hip_bytes: hipstr::HipBytes<'_> =
    capacity_builder::appendable_to_bytes("Hello");
  assert_eq!(hip_bytes.as_slice(), b"Hello");
}
