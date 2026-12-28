use std::fmt::Write;

use capacity_builder::BytesBuilder;
use capacity_builder::CapacityDisplay;
use capacity_builder::StringAppendable;
use capacity_builder::StringBuilder;
use capacity_builder::StringType;
use divan::black_box;
use divan::Bencher;

fn main() {
  // Run registered benchmarks.
  divan::main();
}

mod strings {
  use super::*;

  #[divan::bench]
  fn string_builder() -> String {
    let a = black_box("Hello, ");
    let b = black_box("world!");
    let c = black_box("testing ");
    StringBuilder::<String>::build(|builder| {
      builder.append(a);
      builder.append(b);
      builder.append(c);
    })
    .unwrap()
  }

  #[divan::bench]
  fn text_new() -> String {
    let a = black_box("Hello, ");
    let b = black_box("world!");
    let c = black_box("testing ");
    let mut text = String::new();
    text.push_str(a);
    text.push_str(b);
    text.push_str(c);
    text.shrink_to_fit();
    text
  }

  #[divan::bench]
  fn box_str() -> Box<str> {
    let a = black_box("Hello, ");
    let b = black_box("world!");
    let c = black_box("testing ");
    StringBuilder::<Box<str>>::build(|builder| {
      builder.append(a);
      builder.append(b);
      builder.append(c);
    })
    .unwrap()
  }
}

mod numbers {
  use super::*;

  #[divan::bench]
  fn string_builder() -> String {
    let end = black_box(1000i32);
    StringBuilder::<String>::build(|builder| {
      for i in 0..end {
        builder.append(i);
      }
    })
    .unwrap()
  }

  #[divan::bench]
  fn string_builder_signed() -> String {
    let start = black_box(-500i32);
    let end = black_box(500i32);
    StringBuilder::<String>::build(|builder| {
      for i in start..end {
        builder.append(i);
      }
    })
    .unwrap()
  }

  #[divan::bench]
  fn string_builder_u64() -> String {
    let start = black_box(1_000_000_000u64);
    let end = black_box(1_000_001_000u64);
    StringBuilder::<String>::build(|builder| {
      for i in start..end {
        builder.append(i);
      }
    })
    .unwrap()
  }

  #[divan::bench]
  fn string_builder_i128() -> String {
    let start = black_box(-500i128);
    let end = black_box(500i128);
    StringBuilder::<String>::build(|builder| {
      for i in start..end {
        builder.append(i);
      }
    })
    .unwrap()
  }

  #[divan::bench]
  fn string_builder_i128_large() -> String {
    let base = black_box(10i128.pow(25));
    let count = black_box(1000i128);
    StringBuilder::<String>::build(|builder| {
      for offset in 0..count {
        builder.append(base + offset);
      }
    })
    .unwrap()
  }

  #[divan::bench]
  fn text_new_to_string() -> String {
    let end = black_box(1000i32);
    let mut text = String::new();
    for i in 0..end {
      text.push_str(&i.to_string());
    }
    text.shrink_to_fit();
    text
  }

  #[divan::bench]
  fn text_new_write() -> String {
    let end = black_box(1000i32);
    let mut text = String::new();
    for i in 0..end {
      write!(text, "{}", i).unwrap();
    }
    text.shrink_to_fit();
    text
  }

  #[divan::bench]
  fn text_new_itoa() -> String {
    let end = black_box(1000i32);
    let mut text = String::new();
    for i in 0..end {
      let mut buf = itoa::Buffer::new();
      text.push_str(buf.format(i));
    }
    text.shrink_to_fit();
    text
  }
}

mod small_string_types {
  use super::*;

  #[divan::bench(sample_count = 1000)]
  fn string() -> String {
    let ch = black_box('a');
    let count = black_box(12usize);
    StringBuilder::<String>::build(|builder| build(builder, ch, count)).unwrap()
  }

  #[cfg(feature = "ecow")]
  #[divan::bench(sample_count = 1000)]
  fn ecow() -> ecow::EcoString {
    let ch = black_box('a');
    let count = black_box(12usize);
    StringBuilder::<ecow::EcoString>::build(|builder| build(builder, ch, count))
      .unwrap()
  }

  #[cfg(feature = "hipstr")]
  #[divan::bench(sample_count = 1000)]
  fn hipstr() -> hipstr::HipStr<'static> {
    let ch = black_box('a');
    let count = black_box(12usize);
    StringBuilder::<hipstr::HipStr>::build(|builder| build(builder, ch, count))
      .unwrap()
  }

  fn build<TString: StringType>(
    builder: &mut StringBuilder<'_, TString>,
    ch: char,
    count: usize,
  ) {
    for _ in 0..count {
      builder.append(ch);
    }
  }
}

mod string {
  use super::*;

  #[divan::bench(sample_count = 1000)]
  fn small_string_many_writes() -> String {
    let ch = black_box('a');
    let count = black_box(12usize);
    StringBuilder::<String>::build(|builder| {
      for _ in 0..count {
        builder.append(ch);
      }
    })
    .unwrap()
  }

  #[divan::bench(sample_count = 1000)]
  fn large_string_many_writes() -> String {
    let ch = black_box('a');
    let count = black_box(1024usize);
    StringBuilder::<String>::build(|builder| {
      for _ in 0..count {
        builder.append(ch);
      }
    })
    .unwrap()
  }

  #[divan::bench(sample_count = 1000)]
  fn large_string_several_writes(bencher: Bencher) {
    let text = "testing".repeat(1000);
    bencher.bench(|| {
      let text = black_box(text.as_str());
      StringBuilder::<String>::build(|builder| {
        builder.append(text);
        builder.append(text);
        builder.append(text);
        builder.append(text);
      })
      .unwrap()
    });
  }
}

#[cfg(feature = "ecow")]
mod ecow_bench {
  use super::*;

  #[divan::bench(sample_count = 1000)]
  fn small_string_many_writes() -> ecow::EcoString {
    let ch = black_box('a');
    let count = black_box(12usize);
    StringBuilder::<ecow::EcoString>::build(|builder| {
      for _ in 0..count {
        builder.append(ch);
      }
    })
    .unwrap()
  }

  #[divan::bench(sample_count = 1000)]
  fn large_string_many_writes() -> ecow::EcoString {
    let ch = black_box('a');
    let count = black_box(1024usize);
    StringBuilder::<ecow::EcoString>::build(|builder| {
      for _ in 0..count {
        builder.append(ch);
      }
    })
    .unwrap()
  }

  #[divan::bench(sample_count = 1000)]
  fn large_string_several_writes(bencher: Bencher) {
    let text = "testing".repeat(1000);
    bencher.bench(|| {
      let text = black_box(text.as_str());
      StringBuilder::<ecow::EcoString>::build(|builder| {
        builder.append(text);
        builder.append(text);
        builder.append(text);
        builder.append(text);
      })
      .unwrap()
    });
  }
}

#[cfg(feature = "hipstr")]
mod hipstr_bench {
  use super::*;

  #[divan::bench(sample_count = 1000)]
  fn small_string_many_writes() -> hipstr::HipStr<'static> {
    let ch = black_box('a');
    let count = black_box(12usize);
    StringBuilder::<hipstr::HipStr>::build(|builder| {
      for _ in 0..count {
        builder.append(ch);
      }
    })
    .unwrap()
  }

  #[divan::bench(sample_count = 1000)]
  fn large_string_many_writes() -> hipstr::HipStr<'static> {
    let ch = black_box('a');
    let count = black_box(1024usize);
    StringBuilder::<hipstr::HipStr>::build(|builder| {
      for _ in 0..count {
        builder.append(ch);
      }
    })
    .unwrap()
  }

  #[divan::bench(sample_count = 1000)]
  fn large_string_several_writes(bencher: Bencher) {
    let text = "testing".repeat(1000);
    bencher.bench(|| {
      let text = black_box(text.as_str());
      StringBuilder::<hipstr::HipStr>::build(|builder| {
        builder.append(text);
        builder.append(text);
        builder.append(text);
        builder.append(text);
      })
      .unwrap()
    });
  }
}

mod append_with_replace {
  use super::*;

  #[divan::bench]
  fn single_byte_same_len(bencher: Bencher) {
    let input = "package/sub/module/file/".repeat(50);
    bencher.bench(|| {
      let input = black_box(input.as_str());
      let from = black_box("/");
      let to = black_box("+");
      StringBuilder::<String>::build(|builder| {
        builder.append_with_replace(input, from, to);
      })
      .unwrap()
    });
  }

  #[divan::bench]
  fn single_byte_growing(bencher: Bencher) {
    let input = "package/sub/module/file/".repeat(50);
    bencher.bench(|| {
      let input = black_box(input.as_str());
      let from = black_box("/");
      let to = black_box("::");
      StringBuilder::<String>::build(|builder| {
        builder.append_with_replace(input, from, to);
      })
      .unwrap()
    });
  }

  #[divan::bench]
  fn multi_byte_shrinking(bencher: Bencher) {
    let input = "package::sub::module::file::".repeat(50);
    bencher.bench(|| {
      let input = black_box(input.as_str());
      let from = black_box("::");
      let to = black_box("/");
      StringBuilder::<String>::build(|builder| {
        builder.append_with_replace(input, from, to);
      })
      .unwrap()
    });
  }
}

mod display_fmt {
  use super::*;

  #[derive(CapacityDisplay)]
  struct Version<'a> {
    major: u64,
    minor: u64,
    patch: u64,
    pre: &'a [&'a str],
    build: Option<&'a str>,
  }

  impl<'a> StringAppendable<'a> for &'a Version<'a> {
    #[inline(never)]
    fn append_to_builder<TString: StringType>(
      self,
      builder: &mut StringBuilder<'a, TString>,
    ) {
      builder.append(self.major);
      builder.append('.');
      builder.append(self.minor);
      builder.append('.');
      builder.append(self.patch);
      if !self.pre.is_empty() {
        builder.append('-');
        for (i, part) in self.pre.iter().enumerate() {
          if i > 0 {
            builder.append('.');
          }
          builder.append(*part);
        }
      }
      if let Some(build) = self.build {
        builder.append('+');
        builder.append(build);
      }
    }
  }

  #[divan::bench]
  fn to_string_non_inlined(bencher: Bencher) {
    let pre = ["alpha", "12"];
    let version = Version {
      major: 1,
      minor: 23,
      patch: 456,
      pre: &pre,
      build: Some("exp.sha.5114f85"),
    };
    bencher.bench(|| black_box(&version).to_string());
  }

  #[divan::bench]
  fn fmt_non_inlined(bencher: Bencher) {
    let pre = ["alpha", "12"];
    let version = Version {
      major: 1,
      minor: 23,
      patch: 456,
      pre: &pre,
      build: Some("exp.sha.5114f85"),
    };
    let mut out = String::with_capacity(64);
    bencher.bench_local(|| {
      out.clear();
      write!(out, "{}", black_box(&version)).unwrap();
      black_box(out.as_str());
    });
  }
}

mod bytes_builder {
  use super::*;

  #[divan::bench]
  fn mixed_writes() -> Vec<u8> {
    let count = black_box(128u32);
    let label = black_box("entry");
    let ch = black_box('a');
    BytesBuilder::<Vec<u8>>::build(|builder| {
      for i in 0..count {
        builder.append_le(i);
        builder.append_be(i as u16);
        builder.append(label);
        builder.append(ch);
      }
    })
    .unwrap()
  }

  #[divan::bench]
  fn box_slice() -> Box<[u8]> {
    let count = black_box(128u32);
    let label = black_box("entry");
    let ch = black_box('a');
    BytesBuilder::<Box<[u8]>>::build(|builder| {
      for i in 0..count {
        builder.append_le(i);
        builder.append_be(i as u16);
        builder.append(label);
        builder.append(ch);
      }
    })
    .unwrap()
  }
}
