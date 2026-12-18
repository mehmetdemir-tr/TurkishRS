
<p align="right">
  <a href="README-ENG.md">
    <img src="https://shields.io" alt="English README" />
  </a>
</p>

<p align="center">
    <img src="assets/logo.png" alt="Logo" width="250" height="250" />
</p>


<h1 align="center">TurkishRS - Türkçe Rust Dili</h1>

<p align="center">Cümleler ile yazın, açık kaynak ve hızlı, Rust'ın saf gücü</p>

## Bu projeyi neden geliştirdim
Bunu geliştirdim çünkü bazen C veya Rust’ta, bir saniye bile bakmadan kodu kopyalayıp yapıştırıyordum. Sonra, Türkçe sözdizimiyle yazmanın (düz C’den Türkçe C’ye çevirmenin) eğlenceli olduğunu fark ettim; bu da beni yapay zekadan uzaklaştırdı (çünkü teknik olarak yapay zeka modelleri, makro veya sözdizimi dosyasını vermediğiniz sürece bunu bilmez; ben de bunu yapmadım).

<h2>Özellikleri</h2>

<table>
  <tr>
    <td width="50%">
      <strong>100% Doğal Türkçe Cümle Sözdizimi</strong><br />
      İngilizce kelimeler yerine kurallı Türkçe cümleleri ile yazın
    </td>
    <td width="50%">
      <strong>Morfolojik Ayrıştırıcı</strong><br />
     Gömülü olarak gelen ayrıştırıcı ile tırnak kullanarak yazabilirsiniz (örneğin, <code>from five</code> yerine <code>5'ten</code>, <code>HashMap</code> yerine <code>HashMap'i</code> ve <code>to 10</code> yerine <code>10'a</code> gibi).
    </td>
  </tr>
  <tr>
    <td width="50%">
      <strong>ARM64 / Musl Derleyicisi</strong><br />
     Gömülü ARM64 / Musl derleyicisini destekler.
    </td>
    <td width="50%">
      <strong>Türkçe Derleyici Mesajları</strong><br />
      Yaygın <code>rustc</code> sözdizimi ve tür hatalarını, anlaşılır ve yeni başlayanlar için uygun Türkçe açıklamalara dönüştürür.
    </td>
  </tr>
</table>

## Nasıl Çalışır?


```mermaid
flowchart LR
    A["<b>source.turkrs</b><br/><i>Türkçe Cümleler</i>"] --> B["<b>TurkishRS</b><br/><i>İşleyicisi</i>"]
    B --> C["<b>Makine kodu</b><br/><i>x86_64</i>"]
    B -. "--kod-goster" .-> D["<b>Standart Rust Kodu</b><br/><i>(.rs output)</i>"]
```

---


## İnşa et / Yükle

<p align="center">
    <img src="assets/1797146064637.jpg" alt="Banner 2"/>
</p>


🔴 **UYARI:** **Rust (`rustc` ve `cargo`)** paketlerinin sisteminizde kurulu olduğundan **emin** olun.

## Kurulum
**1. Repo'yu klonlayın ve derleyiciyi inşa edin:**
```bash
git clone https://github.com/mehmetdemir-tr/TurkishRS
cd TurkishRS
cargo build --release
cp target/release/TurkishRS ./turkishrs
```

**2. Herhangi bir `.turkrs` dosyasını derleyin ve çalıştırın:**
```bash
./turkishrs <file>.turkrs
./hello
```

**3. Standart rust kodunu inceleyin (`--kod-goster`):**
```bash
./turkishrs hello.turkrs --kod-goster
```

**4. Cross-Compile (`--hedef`):**
```bash
./turkishrs mkdir.turkrs --hedef <target> (example: aarch64-unknown-linux-musl)
```

## Örnek kod (`mkdir.turkrs`):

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

#### BİLGİ: Sözdizimi referanslarını [SYNTAX-TR.md](SYNTAX-TR.md) dosyasında bulabilirsiniz.

## Yapay Zeka Kullanımı
Y.Z şu amaçlarla kullanılmıştır;
- Mimari inşası,
- Rust hakkında araştırma,
- Hata Ayıklama
- Örnek kodlar

*Kopyala-Yapıştır yapmadım.*

## Lisans

Bu proje **[GNU GPL v3.0 (General Public License](LICENSE)** altında lisanslanmıştır. Kaynak kod lisans kapsamında kullanılabilir, modifiye edilebilir ve incelenebilir.
