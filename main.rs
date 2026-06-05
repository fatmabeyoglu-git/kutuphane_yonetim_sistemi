use std::io;

fn main() {
    let kullanici_adi = "fatma";
    let sifre = "1234";

    println!("=== Kütüphane Yönetim Sistemi ===");

    let mut girilen_kullanici = String::new();
    let mut girilen_sifre = String::new();


    println!("Kullanıcı adını giriniz:");
    io::stdin()
        .read_line(&mut girilen_kullanici)
        .unwrap();

   
    println!("Şifreyi giriniz:");
    io::stdin()
        .read_line(&mut girilen_sifre)
        .unwrap();

    
    if girilen_kullanici.trim() == kullanici_adi
        && girilen_sifre.trim() == sifre
    {
        println!("Giriş başarılı.");

        let mut kitaplar: Vec<String> = Vec::new();

        loop {
            println!("\n=== Menü ===");
            println!("1- Kitap Ekle");
            println!("2- Kitapları Listele");
            println!("3- Kitap Sil");
            println!("4- Çıkış");

            let mut secim = String::new();
            io::stdin().read_line(&mut secim).unwrap();

            match secim.trim() {

                // Kitap ekleme
                "1" => {
                    let mut kitap = String::new();

                    println!("Kitap adını giriniz:");
                    io::stdin()
                    .read_line(&mut kitap)
                    .unwrap();

                    kitaplar.push(kitap.trim().to_string());

                    println!("Kitap eklendi.");
                }

                // Kitap listeleme
                "2" => {
                    println!("\nKitap Listesi:");

                    if kitaplar.is_empty() {
                        println!("Henüz kitap eklenmedi.");
                    } else {
                        for (i, kitap) in kitaplar.iter().enumerate() {
                            println!("{} - {}", i + 1, kitap);
                        }
                    }
                }

                // Kitap silme
                "3" => {
                    let mut silinecek = String::new();

                    println!("Silmek istediğiniz kitabın adını giriniz:");
                    io::stdin()
                    .read_line(&mut silinecek)
                    .unwrap();

                    let silinecek = silinecek.trim();

                    if let Some(index) = kitaplar.iter().position(|x| x == silinecek) {
                        kitaplar.remove(index);
                        println!("Kitap silindi.");
                    } else {
                        println!("Kitap bulunamadı.");
                    }
                }

                // Çıkış
                "4" => {
                    println!("Program kapatıldı.");
                    break;
                }

                // Hatalı seçim
                _ => {
                    println!("Hatalı seçim yaptınız.");
                }
            }
        }

    } else {
        println!("Kullanıcı adı veya şifre yanlış.");
    }
}