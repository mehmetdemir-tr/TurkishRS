mod cevirici;
mod hatalar;
mod tipler;

use cevirici::derle_turkce_rust;
use hatalar::hatayi_turkcelestir;
use std::env;
use std::fs;
use std::path::Path;
use std::process::{Command, exit};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        kullanim_goster();
        exit(1);
    }

    let dosya_yolu = &args[1];
    let kod_goster = args.contains(&String::from("--kod-goster"));

    let mut hedef_mimari: Option<String> = None;
    for i in 0..args.len() {
        if (args[i] == "--hedef" || args[i] == "--target") && i + 1 < args.len() {
            hedef_mimari = Some(args[i + 1].clone());
        }
    }

    let kaynak = fs::read_to_string(dosya_yolu).unwrap_or_else(|_| {
        eprintln!("[Hata] '{}' dosyası okunamadı!", dosya_yolu);
        exit(1);
    });

    let rust_kodu = derle_turkce_rust(&kaynak);

    if kod_goster {
        println!("=== ÜRETİLEN RUST KODU ===\n{}\n==========================", rust_kodu);
    }

    let cikti_adi = dosya_yolu
        .trim_end_matches(".turkrs")
        .trim_end_matches(".trrs");

    let harici_paketler = harici_paketleri_bul(&rust_kodu);

    if harici_paketler.is_empty() {
        rustc_ile_derle(&rust_kodu, cikti_adi, hedef_mimari.as_deref());
    } else {
        cargo_ile_derle(&rust_kodu, cikti_adi, &harici_paketler, hedef_mimari.as_deref());
    }
}

fn kullanim_goster() {
    eprintln!("TurkishRS - Türkçe Rust Derleyicisi");
    eprintln!("Kullanım: turkishrs <dosya.turkrs> [SEÇENEKLER]");
    eprintln!("\nSeçenekler:");
    eprintln!("  --kod-goster              Üretilen standart Rust kodunu ekrana basar");
    eprintln!("  --hedef <mimari>          Çapraz derleme hedefi (Örn: aarch64-unknown-linux-musl)");
}

fn harici_paketleri_bul(rust_kodu: &str) -> Vec<String> {
    let mut paketler = Vec::new();
    let standart_kokler = ["std", "core", "alloc", "crate", "self", "super"];

    for satir in rust_kodu.lines() {
        let temiz = satir.trim();
        if temiz.starts_with("use ") {
            if let Some(kok) = temiz.trim_start_matches("use ").split("::").next() {
                let paket_adi = kok.trim_end_matches(';').trim();
                if !standart_kokler.contains(&paket_adi) && !paketler.contains(&paket_adi.to_string()) {
                    paketler.push(paket_adi.to_string());
                }
            }
        }
    }
    paketler
}

fn rustc_ile_derle(rust_kodu: &str, cikti_adi: &str, hedef: Option<&str>) {
    let gecici_rs = "/tmp/turkishrs_tekil.rs";
    fs::write(gecici_rs, rust_kodu).expect("Geçici Rust dosyası yazılamadı!");

    let mut komut = Command::new("rustc");
    komut.arg(gecici_rs).arg("-O").arg("-o").arg(cikti_adi);

    if let Some(target) = hedef {
        komut.arg("--target").arg(target);
        if target == "aarch64-unknown-linux-musl" {
            komut.arg("-C").arg("linker=aarch64-linux-musl-gcc");
        }
    }

    let sonuc = komut.output().expect("rustc çalıştırılamadı!");
    let _ = fs::remove_file(gecici_rs);

    if !sonuc.status.success() {
        let ham_hata = String::from_utf8_lossy(&sonuc.stderr);
        eprintln!("\n[TurkishRS Derleme Hatası]");
        eprintln!("{}", hatayi_turkcelestir(&ham_hata));
        exit(1);
    }
}

fn cargo_ile_derle(rust_kodu: &str, cikti_adi: &str, paketler: &[String], hedef: Option<&str>) {
    let gecici_proje = "/tmp/turkishrs_cargo_alani";
    let _ = fs::create_dir_all(format!("{}/src", gecici_proje));

    let mut bagimlilik_satirlari = String::new();
    for paket in paketler {
        match paket.as_str() {
            "clap" => bagimlilik_satirlari.push_str("clap = { version = \"4.5\", features = [\"derive\"] }\n"),
            "serde" => bagimlilik_satirlari.push_str("serde = { version = \"1.0\", features = [\"derive\"] }\n"),
            "tokio" => bagimlilik_satirlari.push_str("tokio = { version = \"1\", features = [\"full\"] }\n"),
            diger => bagimlilik_satirlari.push_str(&format!("{} = \"*\"\n", diger)),
        }
    }

    let cargo_toml = format!(
        "[package]\nname = \"turkishrs_cikti\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{}",
        bagimlilik_satirlari
    );

    fs::write(format!("{}/Cargo.toml", gecici_proje), cargo_toml).expect("Cargo.toml yazılamadı!");
    fs::write(format!("{}/src/main.rs", gecici_proje), rust_kodu).expect("src/main.rs yazılamadı!");

    let mut komut = Command::new("cargo");
    komut
        .arg("build")
        .arg("--release")
        .arg("--manifest-path")
        .arg(format!("{}/Cargo.toml", gecici_proje));

    if let Some(target) = hedef {
        komut.arg("--target").arg(target);
        if target == "aarch64-unknown-linux-musl" {
            komut.env("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER", "aarch64-linux-musl-gcc");
        }
    }

    let sonuc = komut.output().expect("cargo çalıştırılamadı!");

    if !sonuc.status.success() {
        let ham_hata = String::from_utf8_lossy(&sonuc.stderr);
        eprintln!("\n[TurkishRS Derleme Hatası]");
        eprintln!("{}", hatayi_turkcelestir(&ham_hata));
        exit(1);
    }

    let uretilen_binary = match hedef {
        Some(target) => format!("{}/target/{}/release/turkishrs_cikti", gecici_proje, target),
        None => format!("{}/target/release/turkishrs_cikti", gecici_proje),
    };

    if Path::new(&uretilen_binary).exists() {
        fs::copy(&uretilen_binary, cikti_adi).expect("Derlenen dosya kopyalanamadı!");
    } else {
        eprintln!("[Hata] Derlenen ikili dosya bulunamadı: {}", uretilen_binary);
        exit(1);
    }
}
