## Available Languages: [Turkish README](README-tr.md)

<p align="center">
    <img src="assets/1797146064637.jpg" alt="Banner 2"/>
</p>

<p align="center">
    <img src="assets/logo.png" alt="Logo" width="250" height="250" />
</p>

<h1 align="center">TurkishRS - Turkish Rust Language</h1>

<p align="center">Write with only sentences, free & open source. Pure power of Rust.</p>

## Why did I built this?
I built this because sometimes in plain C or Rust, i was copy-pasting the code without even looking for a second. Then, i realized that writing in Turkish syntax (translating from plain C to Turkish C) was fun, making me away from AI (because technically AI Models don't know about it unless you gave the macro or syntax file to it, i didnt do that too)

<h2>Features</h2>

<table>
  <tr>
    <td width="50%">
      <strong>100% Natural Turkish Sentence Syntax</strong><br />
      Write your code with grammatical Turkish sentences instead of English words.
    </td>
    <td width="50%">
      <strong>Suffix-Aware Morphological Parser</strong><br />
      Write with a built-in apostrophe (<code>'</code>) suffix stripper (such as <code>5'ten</code> instead of <code>from five</code>, <code>HashMap'i</code> instead of <code>HashMap</code>, and <code>10'a</code> instead of <code>to 10</code>).
    </td>
  </tr>
  <tr>
    <td width="50%">
      <strong>ARM64 / Musl Cross-Compilation</strong><br />
      Supports <code>--hedef aarch64-unknown-linux-musl</code> out of the box to produce statically linked binaries for Raspberry Pi and embedded Linux distributions.
    </td>
    <td width="50%">
      <strong>Turkish Compiler Diagnostics</strong><br />
      Translates common <code>rustc</code> syntax and type errors into clear, beginner-friendly Turkish explanations.
    </td>
  </tr>
</table>

## How It Works


```mermaid
flowchart LR
    A["<b>source.turkrs</b><br/><i>Turkish Sentences</i>"] --> B["<b>TurkishRS</b><br/><i>Parser</i>"]
    B --> C["<b>Native Machine Code</b><br/><i>x86_64 / ARM64 ELF</i>"]
    B -. "--kod-goster" .-> D["<b>Standard Rust Code</b><br/><i>(.rs output)</i>"]
```

---


## Install it / Build it

🔴 **WARNING:** Make sure you have **Rust (`rustc` and `cargo`)** installed on your system.

## Install
**1. Clone the repository and build the TurkishRS compiler:**
```bash
git clone https://github.com/mehmetdemir-tr/TurkishRS
cd TurkishRS
cargo build --release
cp target/release/TurkishRS ./turkishrs
```

**2. Compile and run any `.turkrs` source file:**
```bash
./turkishrs <file>.turkrs
./hello
```

**3. Inspect the generated standard Rust code (`--kod-goster`):**
```bash
./turkishrs hello.turkrs --kod-goster
```

**4. Cross-compile a static binary for ARM64 Systems (`--hedef`):**
```bash
./turkishrs mkdir.turkrs --hedef <target> (example: aarch64-unknown-linux-musl)
```

## Example code (`mkdir.turkrs`)


```turkrs
clap kütüphanesinden Parser'ı kullan.
std kütüphanesinden fs modülünü kullan.
std kütüphanesinden path modülünden PathBuf'ı kullan.
std kütüphanesinden process modülünü kullan.

#[derive(Parser)]
#[command(name = "mkdir", about = "Directory creator")]
yapı Cli basla
    #[arg(short, long)]
    mantıksal olarak parents

    Dizi<PathBuf> olarak paths
bitir

ana fonksiyonunu tanımla
    argumanlar adında Cli::parse() değerinde değişken oluştur.

    argumanlar.paths dizisindeki her yol için dön
        eğer argumanlar.parents doğru'ya eşitse
            if let Err(hata) = fs::create_dir_all(yol) {
                "Hata ({yol:?}): {hata}" hata yazdır.
                process::exit(1);
            }
        yoksa
            if let Err(hata) = fs::create_dir(yol) {
                "Hata ({yol:?}): {hata}" hata yazdır.
                process::exit(1);
            }
        bitir
    bitir
bitir
```

## Syntax & Sentence Patterns Reference

You can find Syntax & Sentence Patterns at [Syntax](SYNTAX.md) file.

## Usage of AI
AI has been used for;
- architecture build,
- research about Rust,
- debugging
- Example codes

*i did not copy-paste the full code*

## License

This project is licensed under the **GNU GPL v3.0 (General Public License)**. The source code is completely open-source and may be freely used, modified, and distributed under the terms of this license.
